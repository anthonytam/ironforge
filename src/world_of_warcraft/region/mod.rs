pub mod types;

use super::WorldOfWarcraftClient;
use self::types::{Region, RegionIndex};
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(RegionApi, regions, {
    index() -> RegionIndex => get_region_index;
    get(id: u32) -> Region => get_region;
});

impl WorldOfWarcraftClient {
    pub async fn get_region_index(&self) -> Result<RegionIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/region/index".to_string(), "dynamic")
            .await
    }

    pub async fn get_region(&self, id: u32) -> Result<Region, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/region/{id}"), "dynamic")
            .await
    }
}
