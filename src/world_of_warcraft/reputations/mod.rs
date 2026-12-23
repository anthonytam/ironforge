pub mod types;

use super::WorldOfWarcraftClient;
use self::types::{
        ReputationFaction, ReputationFactionIndex, ReputationTiers, ReputationTiersIndex,
    };
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(ReputationsApi, reputations, {
    faction_index() -> ReputationFactionIndex => get_reputation_faction_index;
    faction(id: u32) -> ReputationFaction => get_reputation_faction;
    tiers_index() -> ReputationTiersIndex => get_reputation_tiers_index;
    tiers(id: u32) -> ReputationTiers => get_reputation_tiers;
});

impl WorldOfWarcraftClient {
    pub async fn get_reputation_faction_index(
        &self,
    ) -> Result<ReputationFactionIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/reputation-faction/index".to_string(), "static")
            .await
    }
    pub async fn get_reputation_faction(
        &self,
        id: u32,
    ) -> Result<ReputationFaction, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/reputation-faction/{id}"), "static")
            .await
    }
    pub async fn get_reputation_tiers_index(
        &self,
    ) -> Result<ReputationTiersIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/reputation-tiers/index".to_string(), "static")
            .await
    }
    pub async fn get_reputation_tiers(
        &self,
        id: u32,
    ) -> Result<ReputationTiers, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/reputation-tiers/{id}"), "static")
            .await
    }
}
