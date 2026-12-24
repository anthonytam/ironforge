pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{
    ProfessionIndexResponse, ProfessionMediaResponse, ProfessionResponse,
    ProfessionSkillTierResponse, RecipeMediaResponse, RecipeResponse,
};
use super::WorldOfWarcraftClient;

resource!(ProfessionApi, professions);

impl ProfessionApi<'_> {
    /// Fetch a profession and its skill tier links.
    pub async fn get(
        &self,
        profession_id: u32,
    ) -> Result<ProfessionResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/profession/{profession_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List professions.
    pub async fn index(&self) -> Result<ProfessionIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/profession/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch profession icon assets.
    pub async fn media(
        &self,
        profession_id: u32,
    ) -> Result<ProfessionMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/profession/{profession_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Read a skill tier within its parent profession.
    pub async fn skill_tier(
        &self,
        profession_id: u32,
        skill_tier_id: u32,
    ) -> Result<ProfessionSkillTierResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/profession/{profession_id}/skill-tier/{skill_tier_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Read a recipe's reagents and crafted items.
    pub async fn recipe(&self, recipe_id: u32) -> Result<RecipeResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/recipe/{recipe_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch recipe icon assets.
    pub async fn recipe_media(
        &self,
        recipe_id: u32,
    ) -> Result<RecipeMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/recipe/{recipe_id}"),
                crate::Namespace::Static,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use professions().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_profession(
        &self,
        profession_id: u32,
    ) -> Result<ProfessionResponse, BlizzardAPIClientError> {
        self.professions().get(profession_id).await
    }

    #[deprecated(
        note = "Use professions().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_profession_index(
        &self,
    ) -> Result<ProfessionIndexResponse, BlizzardAPIClientError> {
        self.professions().index().await
    }

    #[deprecated(
        note = "Use professions().media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_profession_media(
        &self,
        profession_id: u32,
    ) -> Result<ProfessionMediaResponse, BlizzardAPIClientError> {
        self.professions().media(profession_id).await
    }

    #[deprecated(
        note = "Use professions().skill_tier() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_profession_skill_tier(
        &self,
        profession_id: u32,
        skill_tier_id: u32,
    ) -> Result<ProfessionSkillTierResponse, BlizzardAPIClientError> {
        self.professions()
            .skill_tier(profession_id, skill_tier_id)
            .await
    }

    #[deprecated(
        note = "Use professions().recipe() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_recipe(
        &self,
        recipe_id: u32,
    ) -> Result<RecipeResponse, BlizzardAPIClientError> {
        self.professions().recipe(recipe_id).await
    }

    #[deprecated(
        note = "Use professions().recipe_media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_recipe_media(
        &self,
        recipe_id: u32,
    ) -> Result<RecipeMediaResponse, BlizzardAPIClientError> {
        self.professions().recipe_media(recipe_id).await
    }
}
