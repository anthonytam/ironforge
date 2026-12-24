pub mod types;

use self::types::{Region, RegionIndex};
use super::WorldOfWarcraftClient;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(RegionApi, regions);

impl RegionApi<'_> {
    /// List regions.
    pub async fn index(&self) -> Result<RegionIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/region/index".to_string(),
                crate::Namespace::Dynamic,
            )
            .await
    }

    /// Fetch region details by ID.
    pub async fn get(&self, id: u32) -> Result<Region, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(format!("/data/wow/region/{id}"), crate::Namespace::Dynamic)
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use regions().index() instead. This method will be removed in v1.0.0.")]
    pub async fn get_region_index(&self) -> Result<RegionIndex, BlizzardAPIClientError> {
        self.regions().index().await
    }

    #[deprecated(note = "Use regions().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_region(&self, id: u32) -> Result<Region, BlizzardAPIClientError> {
        self.regions().get(id).await
    }
}
