pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{
    PvpTalentIndexResponse, PvpTalentResponse, TalentIndexResponse, TalentResponse,
    TalentTreeIndexResponse, TalentTreeNodesResponse, TalentTreeResponse,
};
use super::WorldOfWarcraftClient;

resource!(TalentApi, talents);

impl TalentApi<'_> {
    /// Fetch a PvP talent by ID.
    pub async fn pvp_talent(
        &self,
        pvp_talent_id: u32,
    ) -> Result<PvpTalentResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/pvp-talent/{pvp_talent_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List PvP talents.
    pub async fn pvp_talent_index(&self) -> Result<PvpTalentIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/pvp-talent/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch a talent and its playable specialization when present.
    pub async fn get(&self, talent_id: u32) -> Result<TalentResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/talent/{talent_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List talents.
    pub async fn index(&self) -> Result<TalentIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/talent/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Read the talent tree for a tree ID and specialization ID.
    pub async fn tree(
        &self,
        talent_tree_id: u32,
        spec_id: u32,
    ) -> Result<TalentTreeResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/talent-tree/{talent_tree_id}/playable-specialization/{spec_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List available talent tree references.
    pub async fn tree_index(&self) -> Result<TalentTreeIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/talent-tree/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Read nodes for a tree without selecting a specialization.
    pub async fn tree_nodes(
        &self,
        talent_tree_id: u32,
    ) -> Result<TalentTreeNodesResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/talent-tree/{talent_tree_id}"),
                crate::Namespace::Static,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use talents().pvp_talent() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_pvp_talent(
        &self,
        pvp_talent_id: u32,
    ) -> Result<PvpTalentResponse, BlizzardAPIClientError> {
        self.talents().pvp_talent(pvp_talent_id).await
    }

    #[deprecated(
        note = "Use talents().pvp_talent_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_pvp_talent_index(
        &self,
    ) -> Result<PvpTalentIndexResponse, BlizzardAPIClientError> {
        self.talents().pvp_talent_index().await
    }

    #[deprecated(note = "Use talents().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_talent(
        &self,
        talent_id: u32,
    ) -> Result<TalentResponse, BlizzardAPIClientError> {
        self.talents().get(talent_id).await
    }

    #[deprecated(note = "Use talents().index() instead. This method will be removed in v1.0.0.")]
    pub async fn get_talent_index(&self) -> Result<TalentIndexResponse, BlizzardAPIClientError> {
        self.talents().index().await
    }

    #[deprecated(note = "Use talents().tree() instead. This method will be removed in v1.0.0.")]
    pub async fn get_talent_tree(
        &self,
        talent_tree_id: u32,
        spec_id: u32,
    ) -> Result<TalentTreeResponse, BlizzardAPIClientError> {
        self.talents().tree(talent_tree_id, spec_id).await
    }

    #[deprecated(
        note = "Use talents().tree_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_talent_tree_index(
        &self,
    ) -> Result<TalentTreeIndexResponse, BlizzardAPIClientError> {
        self.talents().tree_index().await
    }

    #[deprecated(
        note = "Use talents().tree_nodes() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_talent_tree_nodes(
        &self,
        talent_tree_id: u32,
    ) -> Result<TalentTreeNodesResponse, BlizzardAPIClientError> {
        self.talents().tree_nodes(talent_tree_id).await
    }
}
