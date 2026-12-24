pub mod types;

use super::{
    WorldOfWarcraftClient,
    mount::types::{Mount, MountIndex, MountSearchParameters, MountSearchResponse},
};
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(MountApi, mounts);

impl<'a> MountApi<'a> {
    /// List mounts.
    pub async fn index(&self) -> Result<MountIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/mount/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch mount details by ID.
    pub async fn get(&self, id: u32) -> Result<Mount, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(format!("/data/wow/mount/{id}"), crate::Namespace::Static)
            .await
    }

    /// Search mounts and return one page of matches.
    pub async fn search(
        &self,
        params: &MountSearchParameters,
    ) -> Result<MountSearchResponse, BlizzardAPIClientError> {
        self.search_with(&self.search_query(params)).await
    }

    /// Search mounts one page at a time, starting at the requested page.
    /// Only the client is borrowed. See [`SearchPaginator`](crate::SearchPaginator).
    ///
    /// ```no_run
    /// # use ironforge::world_of_warcraft::mount::types::MountSearchParameters;
    /// # async fn example(wow: &ironforge::WorldOfWarcraftClient, params: &MountSearchParameters) -> ironforge::Result<()> {
    /// let mut pages = wow.mounts().search_pages(params).max_pages(2);
    /// while let Some(page) = pages.next_page().await? {
    ///     println!("Page {} of {}", page.page, page.page_count);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn search_pages(
        &self,
        params: &MountSearchParameters,
    ) -> crate::SearchPaginator<'a, types::MountSearchResponseItem> {
        Self::SEARCH.pages(self.wow, self.search_query(params))
    }

    /// Fetch one typed page using custom Blizzard search fields and operators.
    pub async fn search_with(
        &self,
        query: &crate::SearchQuery,
    ) -> crate::Result<MountSearchResponse> {
        Self::SEARCH.fetch(self.wow, query).await
    }

    /// Paginate a custom query. The paginator owns a copy of the query.
    pub fn search_pages_with(
        &self,
        query: &crate::SearchQuery,
    ) -> crate::SearchPaginator<'a, types::MountSearchResponseItem> {
        Self::SEARCH.pages(self.wow, query.clone())
    }

    const SEARCH: super::search::SearchEndpoint = super::search::SearchEndpoint {
        document: "mount",
        namespace: crate::Namespace::Static,
    };

    fn search_query(&self, params: &MountSearchParameters) -> crate::SearchQuery {
        super::SearchQuery::ordered(params._page, params.orderby.as_deref()).localized(
            "name",
            params.name.as_deref(),
            params.locale.as_deref(),
            self.wow.client.locale(),
        )
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use mounts().index() instead. This method will be removed in v1.0.0.")]
    pub async fn get_mount_index(&self) -> Result<MountIndex, BlizzardAPIClientError> {
        self.mounts().index().await
    }

    #[deprecated(note = "Use mounts().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_mount(&self, id: u32) -> Result<Mount, BlizzardAPIClientError> {
        self.mounts().get(id).await
    }

    #[deprecated(note = "Use mounts().search() instead. This method will be removed in v1.0.0.")]
    pub async fn search_mounts(
        &self,
        params: &MountSearchParameters,
    ) -> Result<MountSearchResponse, BlizzardAPIClientError> {
        self.mounts().search(params).await
    }
}
