pub mod types;

use super::{
    WorldOfWarcraftClient,
    mount::types::{Mount, MountIndex, MountSearchParameters, MountSearchResponse},
};
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(MountApi, mounts);

impl<'a> MountApi<'a> {
    pub async fn index(&self) -> Result<MountIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/mount/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    pub async fn get(&self, id: u32) -> Result<Mount, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(format!("/data/wow/mount/{id}"), crate::Namespace::Static)
            .await
    }

    pub async fn search(
        &self,
        params: &MountSearchParameters,
    ) -> Result<MountSearchResponse, BlizzardAPIClientError> {
        self.search_request(params).fetch(self.wow).await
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
        self.search_request(params).pages(self.wow)
    }

    fn search_request(&self, params: &MountSearchParameters) -> super::search::SearchRequest {
        let query = super::SearchQuery::ordered(params._page, params.orderby.as_deref()).localized(
            "name",
            params.name.as_deref(),
            params.locale.as_deref(),
            self.wow.client.locale(),
        );
        super::search::SearchRequest {
            document: "mount",
            namespace: crate::Namespace::Static,
            query,
        }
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
