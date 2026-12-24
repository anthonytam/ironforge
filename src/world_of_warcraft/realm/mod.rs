pub mod types;

use self::types::{Realm, RealmIndex, RealmSearchParameters, RealmSearchResponse};
use super::WorldOfWarcraftClient;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(RealmApi, realms);

impl<'a> RealmApi<'a> {
    pub async fn index(&self) -> Result<RealmIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/realm/index".to_string(),
                crate::Namespace::Dynamic,
            )
            .await
    }

    pub async fn get(&self, realm_slug: impl AsRef<str>) -> Result<Realm, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/realm/{}", realm_slug.as_ref()),
                crate::Namespace::Dynamic,
            )
            .await
    }

    pub async fn search(
        &self,
        params: &RealmSearchParameters,
    ) -> Result<RealmSearchResponse, BlizzardAPIClientError> {
        self.search_request(params).fetch(self.wow).await
    }

    /// Search realms one page at a time, starting at the requested page.
    /// Only the client is borrowed. See [`SearchPaginator`](crate::SearchPaginator).
    ///
    /// ```no_run
    /// # use ironforge::world_of_warcraft::realm::types::RealmSearchParameters;
    /// # async fn example(wow: &ironforge::WorldOfWarcraftClient, params: &RealmSearchParameters) -> ironforge::Result<()> {
    /// let mut pages = wow.realms().search_pages(params).max_pages(2);
    /// while let Some(page) = pages.next_page().await? {
    ///     println!("Page {} of {}", page.page, page.page_count);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn search_pages(
        &self,
        params: &RealmSearchParameters,
    ) -> crate::SearchPaginator<'a, types::RealmSearchResponseItem> {
        self.search_request(params).pages(self.wow)
    }

    fn search_request(&self, params: &RealmSearchParameters) -> super::search::SearchRequest {
        let mut query = super::SearchQuery::ordered(params._page, params.orderby.as_deref());
        if let Some(value) = &params.timezone {
            query = query.field("timezone", value);
        }
        super::search::SearchRequest {
            document: "realm",
            namespace: crate::Namespace::Dynamic,
            query,
        }
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use realms().index() instead. This method will be removed in v1.0.0.")]
    pub async fn get_realm_index(&self) -> Result<RealmIndex, BlizzardAPIClientError> {
        self.realms().index().await
    }

    #[deprecated(note = "Use realms().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_realm(&self, realm_slug: String) -> Result<Realm, BlizzardAPIClientError> {
        self.realms().get(realm_slug).await
    }

    #[deprecated(note = "Use realms().search() instead. This method will be removed in v1.0.0.")]
    pub async fn search_realm(
        &self,
        params: &RealmSearchParameters,
    ) -> Result<RealmSearchResponse, BlizzardAPIClientError> {
        self.realms().search(params).await
    }
}
