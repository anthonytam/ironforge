pub mod types;

use super::{
    WorldOfWarcraftClient,
    types::common::SearchResponse,
    mount::types::{Mount, MountIndex, MountSearchParameters, MountSearchResponseItem},
};
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(MountApi, mounts, {
    index() -> MountIndex => get_mount_index;
    get(id: u32) -> Mount => get_mount;
    search(params: &MountSearchParameters) -> SearchResponse<MountSearchResponseItem> => search_mounts;
});

impl WorldOfWarcraftClient {
    pub async fn get_mount_index(&self) -> Result<MountIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/mount/index".to_string(), "static")
            .await
    }

    pub async fn get_mount(&self, id: u32) -> Result<Mount, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/mount/{id}"), "static")
            .await
    }

    pub async fn search_mounts(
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
            let locale = params.locale.as_deref().unwrap_or("en_US");
            query = query.field(format!("name.{locale}"), value);
        }
        self.search("mount", "static", &query).await
    }
}
