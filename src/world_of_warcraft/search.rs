//! [Blizzard search syntax](https://community.developer.battle.net/documentation/world-of-warcraft/guides/search).
use super::{BlizzardAPIClientError, WorldOfWarcraftClient};
use serde::de::DeserializeOwned;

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
    pub fn page(self, page: u32) -> Self {
        self.field("_page", page)
    }
    /// Blizzard accepts page sizes from 1 through 1000.
    pub fn page_size(self, size: u32) -> Self {
        self.field("_pageSize", size)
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
        response.json().await.map_err(|err| {
            BlizzardAPIClientError::DeserializationError(format!(
                "Failed to deserialize {document} search results: {err}"
            ))
        })
    }
}
