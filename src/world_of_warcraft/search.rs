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
///     .field("id", "[10,100)")
///     .exclude("status.type", "DOWN||UNKNOWN")
///     .order_by("id:desc,name:asc")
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
/// let query = SearchQuery::new().field("level", "[100,200]").order_by("id:asc");
/// let page = wow.items().search_with(&query).await?;
/// let mut pages = wow.items().search_pages_with(&query).max_pages(2);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Default)]
#[must_use]
pub struct SearchQuery(Vec<(String, String)>);

impl SearchQuery {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn field(mut self, key: impl Into<String>, value: impl ToString) -> Self {
        self.0.push((key.into(), value.to_string()));
        self
    }

    /// Encode Blizzard's `field!=value` operator with the ! on the key.
    pub fn exclude(self, key: &str, value: impl ToString) -> Self {
        self.field(format!("{key}!"), value)
    }

    pub fn order_by(self, fields: impl ToString) -> Self {
        self.field("orderby", fields)
    }

    fn replace(&mut self, key: &str, value: u32) {
        self.0.retain(|(name, _)| name != key);
        self.0.push((key.into(), value.to_string()));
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
        let path = format!("/data/wow/search/{document}");
        let response = self
            .client
            .send_with_query(path, namespace, &query.0)
            .await?;
        crate::client::decode_json(response).await
    }
}

#[cfg(test)]
mod tests {
    use super::SearchQuery;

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
            .0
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
