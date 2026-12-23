pub mod types;

use super::{
    WorldOfWarcraftClient,
    mount::types::{Mount, MountIndex, MountSearchParameters, MountSearchResponseItem},
    types::common::SearchResponse,
};
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(MountApi, mounts);

impl MountApi<'_> {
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
    ) -> Result<SearchResponse<MountSearchResponseItem>, BlizzardAPIClientError> {
        let mut query = super::SearchQuery::new();
        if let Some(page) = params._page {
            query = query.page(page);
        }
        if let Some(order) = &params.orderby {
            query = query.order_by(order);
        }
        if let Some(value) = &params.name {
            let default_locale = self.wow.client.locale().to_string();
            let locale = params.locale.as_deref().unwrap_or(&default_locale);
            query = query.field(format!("name.{locale}"), value);
        }
        self.wow
            .search("mount", crate::Namespace::Static, &query)
            .await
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
    ) -> Result<SearchResponse<MountSearchResponseItem>, BlizzardAPIClientError> {
        self.mounts().search(params).await
    }
}
