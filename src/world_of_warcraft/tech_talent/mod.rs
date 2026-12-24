pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{
    TechTalentIndexResponse, TechTalentMediaResponse, TechTalentResponse,
    TechTalentTreeIndexResponse, TechTalentTreeResponse,
};
use super::WorldOfWarcraftClient;

resource!(TechTalentApi, tech_talents);

impl TechTalentApi<'_> {
    /// Fetch a tech talent and any prerequisite or spell tooltip.
    pub async fn get(
        &self,
        tech_talent_id: u32,
    ) -> Result<TechTalentResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/tech-talent/{tech_talent_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List tech talents.
    pub async fn index(&self) -> Result<TechTalentIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/tech-talent/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch tech talent media assets.
    pub async fn media(
        &self,
        tech_talent_id: u32,
    ) -> Result<TechTalentMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/tech-talent/{tech_talent_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch a tech talent tree. A tree can be independent of a playable class.
    pub async fn tree(
        &self,
        tech_talent_tree_id: u32,
    ) -> Result<TechTalentTreeResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/tech-talent-tree/{tech_talent_tree_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List tech talent trees.
    pub async fn tree_index(&self) -> Result<TechTalentTreeIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/tech-talent-tree/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use tech_talents().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_tech_talent(
        &self,
        tech_talent_id: u32,
    ) -> Result<TechTalentResponse, BlizzardAPIClientError> {
        self.tech_talents().get(tech_talent_id).await
    }

    #[deprecated(
        note = "Use tech_talents().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_tech_talent_index(
        &self,
    ) -> Result<TechTalentIndexResponse, BlizzardAPIClientError> {
        self.tech_talents().index().await
    }

    #[deprecated(
        note = "Use tech_talents().media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_tech_talent_media(
        &self,
        tech_talent_id: u32,
    ) -> Result<TechTalentMediaResponse, BlizzardAPIClientError> {
        self.tech_talents().media(tech_talent_id).await
    }

    #[deprecated(
        note = "Use tech_talents().tree() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_tech_talent_tree(
        &self,
        tech_talent_tree_id: u32,
    ) -> Result<TechTalentTreeResponse, BlizzardAPIClientError> {
        self.tech_talents().tree(tech_talent_tree_id).await
    }

    #[deprecated(
        note = "Use tech_talents().tree_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_tech_talent_tree_index(
        &self,
    ) -> Result<TechTalentTreeIndexResponse, BlizzardAPIClientError> {
        self.tech_talents().tree_index().await
    }
}
