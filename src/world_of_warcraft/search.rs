//! [Blizzard search syntax](https://community.developer.battle.net/documentation/world-of-warcraft/guides/search).
use super::{BlizzardAPIClientError, WorldOfWarcraftClient};
use serde::de::DeserializeOwned;

mod paginator;
pub use paginator::SearchPaginator;

/// Ordered, unencoded search terms. Multiple fields are ANDed. Use dotted
/// names for nested or localized fields, `||` for OR and brackets or
/// parentheses for numeric ranges. Media filters such as `_tag` are fields too.
///
/// ```
/// use ironforge::world_of_warcraft::SearchQuery;
/// let query = SearchQuery::new()
///     .field("realms.timezone", "America/New_York")
///     .range("id", 10..100)
///     .exclude_any("status.type", ["DOWN", "UNKNOWN"])
///     .descending("id").ascending("name")
///     .page(1).page_size(100);
/// ```
///
/// Use parameter defaults for simple searches or pass a custom query to
/// the same resource. Both forms return the resource's typed results.
///
/// ```no_run
/// use ironforge::{SearchQuery, WorldOfWarcraftClient};
/// use ironforge::world_of_warcraft::item::types::ItemSearchParameters;
///
/// # async fn example(wow: &WorldOfWarcraftClient) -> ironforge::Result<()> {
/// let params = ItemSearchParameters {
///     name: Some("Thunderfury".into()),
///     ..Default::default()
/// };
/// let page = wow.items().search(&params).await?;
/// let query = SearchQuery::new().range("level", 100..=200).ascending("id");
/// let page = wow.items().search_with(&query).await?;
/// let mut pages = wow.items().search_pages_with(&query).max_pages(2);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Default)]
#[must_use]
pub struct SearchQuery {
    terms: Vec<(String, String)>,
    empty_filter: bool,
}

impl SearchQuery {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn field(mut self, key: impl Into<String>, value: impl ToString) -> Self {
        self.terms.push((key.into(), value.to_string()));
        self
    }

    /// Encode Blizzard's `field!=value` operator with the ! on the key.
    pub fn exclude(self, key: &str, value: impl ToString) -> Self {
        self.field(format!("{key}!"), value)
    }

    /// Filter using Rust range bounds. For example, `100..200` becomes
    /// `[100,200)`, `100..` becomes `[100,]`, and `..=200` becomes `[,200]`.
    /// A fully unbounded range adds no filter.
    pub fn range<T: std::fmt::Display>(
        self,
        key: impl Into<String>,
        range: impl std::ops::RangeBounds<T>,
    ) -> Self {
        use std::ops::Bound::*;
        let (start, end) = (range.start_bound(), range.end_bound());
        let left = match start {
            Included(n) => format!("[{n}"),
            Excluded(n) => format!("({n}"),
            Unbounded => match end {
                Included(_) => "[".into(),
                Excluded(_) => "(".into(),
                Unbounded => return self,
            },
        };
        let right = match end {
            Included(n) => format!("{n}]"),
            Excluded(n) => format!("{n})"),
            Unbounded if matches!(start, Included(_)) => "]".into(),
            Unbounded => ")".into(),
        };
        self.field(key, format!("{left},{right}"))
    }

    /// Match any of the supplied values using Blizzard's `||` operator.
    /// An empty list causes a configuration error when the search runs.
    pub fn any_of<V: ToString>(
        mut self,
        key: impl Into<String>,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        let mut values = values.into_iter();
        let Some(first) = values.next() else {
            self.empty_filter = true;
            return self;
        };
        let mut expression = first.to_string();
        for value in values {
            expression.push_str("||");
            expression.push_str(&value.to_string());
        }
        self.field(key, expression)
    }

    /// Exclude all supplied values using `field!=a||b`. Empty lists produce
    /// a configuration error when the search runs.
    pub fn exclude_any<V: ToString>(self, key: &str, values: impl IntoIterator<Item = V>) -> Self {
        self.any_of(format!("{key}!"), values)
    }

    /// Append a raw sort expression, for example `"level:desc,id:asc"`.
    /// Sort keys share one `orderby` parameter in the order they are added.
    pub fn order_by(mut self, fields: impl ToString) -> Self {
        let term = fields.to_string();
        if let Some((_, order)) = self
            .terms
            .iter_mut()
            .rev()
            .find(|(name, _)| name == "orderby")
        {
            if !order.is_empty() {
                order.push(',');
            }
            order.push_str(&term);
            self
        } else {
            self.field("orderby", term)
        }
    }

    /// Append an ascending sort key to the current ordering.
    pub fn ascending(self, key: &str) -> Self {
        self.order_by(format!("{key}:asc"))
    }

    /// Append a descending sort key to the current ordering.
    pub fn descending(self, key: &str) -> Self {
        self.order_by(format!("{key}:desc"))
    }

    fn replace(&mut self, key: &str, value: u32) {
        self.terms.retain(|(name, _)| name != key);
        self.terms.push((key.into(), value.to_string()));
    }

    /// Set the one-based page, replacing any previous page selection.
    pub fn page(mut self, page: u32) -> Self {
        self.replace("_page", page);
        self
    }
    /// Blizzard accepts page sizes from 1 through 1000.
    pub fn page_size(mut self, size: u32) -> Self {
        self.replace("_pageSize", size);
        self
    }
}

// Keep the typed and custom search methods on the same document and namespace.
// Each resource supplies search_query to translate its filter parameters.
macro_rules! resource_search {
    ($api:ident, $doc:literal, $namespace:ident, $params:ty, $page:ty, $hit:ty) => {
        impl<'a> $api<'a> {
            const SEARCH: super::search::SearchEndpoint = super::search::SearchEndpoint {
                document: $doc,
                namespace: crate::Namespace::$namespace,
            };

            /// Fetch one page using the resource's typed filters.
            pub async fn search(&self, params: &$params) -> crate::Result<$page> {
                self.search_with(&self.search_query(params)).await
            }

            /// Fetch pages on demand. The paginator owns the filter values.
            pub fn search_pages(&self, params: &$params) -> crate::SearchPaginator<'a, $hit> {
                Self::SEARCH.pages(self.wow, self.search_query(params))
            }

            /// Fetch a typed page using custom Blizzard filters.
            pub async fn search_with(&self, query: &crate::SearchQuery) -> crate::Result<$page> {
                Self::SEARCH.fetch(self.wow, query).await
            }

            /// Paginate a custom query. The paginator owns a copy of the query.
            pub fn search_pages_with(
                &self,
                query: &crate::SearchQuery,
            ) -> crate::SearchPaginator<'a, $hit> {
                Self::SEARCH.pages(self.wow, query.clone())
            }
        }
    };
}
pub(super) use resource_search;

/// Route shared by a resource's parameter and custom query methods.
pub(super) struct SearchEndpoint {
    pub document: &'static str,
    pub namespace: crate::Namespace,
}

impl SearchEndpoint {
    pub fn pages<T>(
        self,
        wow: &WorldOfWarcraftClient,
        query: SearchQuery,
    ) -> SearchPaginator<'_, T> {
        SearchPaginator::new(wow, self.document, self.namespace, query)
    }

    pub async fn fetch<T: DeserializeOwned>(
        self,
        wow: &WorldOfWarcraftClient,
        query: &SearchQuery,
    ) -> crate::Result<T> {
        wow.search(self.document, self.namespace, query).await
    }
}

impl SearchQuery {
    pub(super) fn ordered(page: Option<u32>, order: Option<&str>) -> Self {
        let mut query = Self::new();
        if let Some(page) = page {
            query = query.page(page);
        }
        if let Some(order) = order {
            query = query.order_by(order);
        }
        query
    }

    pub(super) fn localized(
        self,
        field: &str,
        value: Option<&str>,
        locale: Option<&str>,
        default: crate::Locale,
    ) -> Self {
        match value {
            Some(value) => {
                let locale = locale
                    .map(str::to_owned)
                    .unwrap_or_else(|| default.to_string());
                self.field(format!("{field}.{locale}"), value)
            }
            None => self,
        }
    }
}

impl WorldOfWarcraftClient {
    /// Search an arbitrary document type, e.g. `"connected-realm"` with
    /// namespace `"dynamic"`. Choose a typed response or `serde_json::Value`.
    /// The client supplies the namespace region and response locale.
    pub async fn search<T: DeserializeOwned>(
        &self,
        document: &str,
        namespace: impl AsRef<str>,
        query: &SearchQuery,
    ) -> Result<T, BlizzardAPIClientError> {
        if query.empty_filter {
            return Err(BlizzardAPIClientError::ConfigurationError(
                "Search value lists must contain at least one value".into(),
            ));
        }
        let path = format!("/data/wow/search/{document}");
        let response = self
            .client
            .send_with_query(path, namespace, &query.terms)
            .await?;
        crate::client::decode_json(response).await
    }
}

#[cfg(test)]
mod tests {
    use super::SearchQuery;

    #[test]
    fn ranges_use_blizzard_boundaries() {
        use std::ops::Bound::{Excluded, Included};
        let query = SearchQuery::new()
            .range("id", 1u32..10)
            .range("id", -4..=0)
            .range("id", 2..)
            .range("id", ..10)
            .range("id", ..=10)
            .range("id", (Excluded(2), Included(5)))
            .range::<u32>("id", ..);
        let values: Vec<_> = query
            .terms
            .iter()
            .map(|(_, value)| value.as_str())
            .collect();
        assert_eq!(
            values,
            ["[1,10)", "[-4,0]", "[2,]", "(,10)", "[,10]", "(2,5]"]
        );
    }

    #[test]
    fn helpers_preserve_raw_terms_and_sort_priority() {
        let query = SearchQuery::new()
            .field("_tag", "a")
            .order_by("level:desc")
            .any_of("id", [1, 2])
            .field("_tag", "b")
            .ascending("name")
            .order_by("id:desc")
            .exclude("status.type", "DOWN");
        assert_eq!(
            query.terms,
            [
                ("_tag".into(), "a".into()),
                ("orderby".into(), "level:desc,name:asc,id:desc".into()),
                ("id".into(), "1||2".into()),
                ("_tag".into(), "b".into()),
                ("status.type!".into(), "DOWN".into()),
            ]
        );
    }

    #[test]
    fn pagination_replaces_only_reserved_terms() {
        let query = SearchQuery::new()
            .page(1)
            .field("id", "[1,20]")
            .field("_page", 2)
            .page_size(20)
            .field("id", "[5,15]")
            .page(3)
            .page_size(10);
        let pairs: Vec<_> = query
            .terms
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        assert_eq!(
            pairs,
            [
                ("id", "[1,20]"),
                ("id", "[5,15]"),
                ("_page", "3"),
                ("_pageSize", "10")
            ]
        );
    }
}
