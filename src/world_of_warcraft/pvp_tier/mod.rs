pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{PvpTierIndexResponse, PvpTierMediaResponse, PvpTierResponse};
use super::WorldOfWarcraftClient;

resource!(PvpTierApi, pvp_tiers);

impl PvpTierApi<'_> {
    /// Fetch pvp_tier details by ID.
    pub async fn get(&self, pvp_tier_id: u32) -> Result<PvpTierResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/pvp-tier/{pvp_tier_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List pvp_tiers.
    pub async fn index(&self) -> Result<PvpTierIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/pvp-tier/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch media assets for the specified pvp_tier ID.
    pub async fn media(
        &self,
        pvp_tier_id: u32,
    ) -> Result<PvpTierMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/pvp-tier/{pvp_tier_id}"),
                crate::Namespace::Static,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use pvp_tiers().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_pvp_tier(
        &self,
        pvp_tier_id: u32,
    ) -> Result<PvpTierResponse, BlizzardAPIClientError> {
        self.pvp_tiers().get(pvp_tier_id).await
    }

    #[deprecated(note = "Use pvp_tiers().index() instead. This method will be removed in v1.0.0.")]
    pub async fn get_pvp_tier_index(&self) -> Result<PvpTierIndexResponse, BlizzardAPIClientError> {
        self.pvp_tiers().index().await
    }

    #[deprecated(note = "Use pvp_tiers().media() instead. This method will be removed in v1.0.0.")]
    pub async fn get_pvp_tier_media(
        &self,
        pvp_tier_id: u32,
    ) -> Result<PvpTierMediaResponse, BlizzardAPIClientError> {
        self.pvp_tiers().media(pvp_tier_id).await
    }
}
