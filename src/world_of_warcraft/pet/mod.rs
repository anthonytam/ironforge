pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::{
        PetAbilityIndexResponse, PetAbilityMediaResponse, PetAbilityResponse, PetIndexResponse,
        PetMediaResponse, PetResponse,
    };

resource!(PetApi, pets, {
    get(pet_id: u32) -> PetResponse => get_pet;
    index() -> PetIndexResponse => get_pet_index;
    media(pet_id: u32) -> PetMediaResponse => get_pet_media;
    ability(pet_ability_id: u32) -> PetAbilityResponse => get_pet_ability;
    ability_index() -> PetAbilityIndexResponse => get_pet_ability_index;
    ability_media(pet_ability_id: u32) -> PetAbilityMediaResponse => get_pet_ability_media;
});

impl WorldOfWarcraftClient {
    pub async fn get_pet(&self, pet_id: u32) -> Result<PetResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/pet/{pet_id}"), "static")
            .await
    }

    pub async fn get_pet_index(&self) -> Result<PetIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/pet/index".to_string(), "static")
            .await
    }

    pub async fn get_pet_media(
        &self,
        pet_id: u32,
    ) -> Result<PetMediaResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/media/pet/{pet_id}"), "static")
            .await
    }

    pub async fn get_pet_ability(
        &self,
        pet_ability_id: u32,
    ) -> Result<PetAbilityResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/pet-ability/{pet_ability_id}"),
                "static",
            )
            .await
    }

    pub async fn get_pet_ability_index(
        &self,
    ) -> Result<PetAbilityIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/pet-ability/index".to_string(), "static")
            .await
    }

    pub async fn get_pet_ability_media(
        &self,
        pet_ability_id: u32,
    ) -> Result<PetAbilityMediaResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/media/pet-ability/{pet_ability_id}"),
                "static",
            )
            .await
    }
}
