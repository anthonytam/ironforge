pub mod types;

use self::types::{
    ReputationFaction, ReputationFactionIndex, ReputationTiers, ReputationTiersIndex,
};
use super::WorldOfWarcraftClient;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(ReputationsApi, reputations);

impl ReputationsApi<'_> {
    /// List factions, including the roots of the faction hierarchy.
    pub async fn faction_index(&self) -> Result<ReputationFactionIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/reputation-faction/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }
    /// Read a faction and its reputation tier link.
    pub async fn faction(&self, id: u32) -> Result<ReputationFaction, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/reputation-faction/{id}"),
                crate::Namespace::Static,
            )
            .await
    }
    /// List reputation tier sets.
    pub async fn tiers_index(&self) -> Result<ReputationTiersIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/reputation-tiers/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }
    /// Read tier names and signed standing thresholds for a tier set.
    pub async fn tiers(&self, id: u32) -> Result<ReputationTiers, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/reputation-tiers/{id}"),
                crate::Namespace::Static,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use reputations().faction_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_reputation_faction_index(
        &self,
    ) -> Result<ReputationFactionIndex, BlizzardAPIClientError> {
        self.reputations().faction_index().await
    }

    #[deprecated(
        note = "Use reputations().faction() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_reputation_faction(
        &self,
        id: u32,
    ) -> Result<ReputationFaction, BlizzardAPIClientError> {
        self.reputations().faction(id).await
    }

    #[deprecated(
        note = "Use reputations().tiers_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_reputation_tiers_index(
        &self,
    ) -> Result<ReputationTiersIndex, BlizzardAPIClientError> {
        self.reputations().tiers_index().await
    }

    #[deprecated(
        note = "Use reputations().tiers() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_reputation_tiers(
        &self,
        id: u32,
    ) -> Result<ReputationTiers, BlizzardAPIClientError> {
        self.reputations().tiers(id).await
    }
}
