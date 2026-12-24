pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{
    PetAbilityIndexResponse, PetAbilityMediaResponse, PetAbilityResponse, PetIndexResponse,
    PetMediaResponse, PetResponse,
};
use super::WorldOfWarcraftClient;

resource!(PetApi, pets);

impl PetApi<'_> {
    /// Fetch a battle pet species and its abilities by species ID.
    pub async fn get(&self, pet_id: u32) -> Result<PetResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(format!("/data/wow/pet/{pet_id}"), crate::Namespace::Static)
            .await
    }

    /// List battle pet species.
    pub async fn index(&self) -> Result<PetIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize("/data/wow/pet/index".to_string(), crate::Namespace::Static)
            .await
    }

    /// Fetch artwork for a battle pet species.
    pub async fn media(&self, pet_id: u32) -> Result<PetMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/pet/{pet_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch a battle pet ability by ability ID.
    pub async fn ability(
        &self,
        pet_ability_id: u32,
    ) -> Result<PetAbilityResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/pet-ability/{pet_ability_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List battle pet abilities.
    pub async fn ability_index(&self) -> Result<PetAbilityIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/pet-ability/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch artwork for a battle pet ability.
    pub async fn ability_media(
        &self,
        pet_ability_id: u32,
    ) -> Result<PetAbilityMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/pet-ability/{pet_ability_id}"),
                crate::Namespace::Static,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use pets().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_pet(&self, pet_id: u32) -> Result<PetResponse, BlizzardAPIClientError> {
        self.pets().get(pet_id).await
    }

    #[deprecated(note = "Use pets().index() instead. This method will be removed in v1.0.0.")]
    pub async fn get_pet_index(&self) -> Result<PetIndexResponse, BlizzardAPIClientError> {
        self.pets().index().await
    }

    #[deprecated(note = "Use pets().media() instead. This method will be removed in v1.0.0.")]
    pub async fn get_pet_media(
        &self,
        pet_id: u32,
    ) -> Result<PetMediaResponse, BlizzardAPIClientError> {
        self.pets().media(pet_id).await
    }

    #[deprecated(note = "Use pets().ability() instead. This method will be removed in v1.0.0.")]
    pub async fn get_pet_ability(
        &self,
        pet_ability_id: u32,
    ) -> Result<PetAbilityResponse, BlizzardAPIClientError> {
        self.pets().ability(pet_ability_id).await
    }

    #[deprecated(
        note = "Use pets().ability_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_pet_ability_index(
        &self,
    ) -> Result<PetAbilityIndexResponse, BlizzardAPIClientError> {
        self.pets().ability_index().await
    }

    #[deprecated(
        note = "Use pets().ability_media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_pet_ability_media(
        &self,
        pet_ability_id: u32,
    ) -> Result<PetAbilityMediaResponse, BlizzardAPIClientError> {
        self.pets().ability_media(pet_ability_id).await
    }
}
