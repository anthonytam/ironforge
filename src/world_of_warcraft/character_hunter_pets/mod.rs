pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;

// Compatibility names for the former response module.
#[deprecated(note = "Use types::CharacterHunterPetsSummaryResponse instead. Removed in v1.0.0.")]
pub type CharacterHunterPetsSummaryResponse = types::CharacterHunterPetsSummaryResponse;
#[deprecated(note = "Use types::CharacterHunterPetsCharacter instead. Removed in v1.0.0.")]
pub type Character = types::CharacterHunterPetsCharacter;
#[deprecated(note = "Use world_of_warcraft::types::common::Href instead. Removed in v1.0.0.")]
pub type Key = super::types::common::Href;
#[deprecated(note = "Use types::CharacterHunterPetsRealm instead. Removed in v1.0.0.")]
pub type Realm = types::CharacterHunterPetsRealm;
#[deprecated(note = "Use types::CharacterHunterPet instead. Removed in v1.0.0.")]
pub type HunterPet = types::CharacterHunterPet;
#[deprecated(note = "Use types::CharacterHunterPetCreature instead. Removed in v1.0.0.")]
pub type Creature = types::CharacterHunterPetCreature;

resource!(CharacterHunterPetsApi, character_hunter_pets);

impl CharacterHunterPetsApi<'_> {
    /// Read hunter pet data for a hunter. For battle pets use the character collections
    /// resource.
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<types::CharacterHunterPetsSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/hunter-pets"),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_hunter_pets().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_hunter_pets_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<types::CharacterHunterPetsSummaryResponse, BlizzardAPIClientError> {
        self.character_hunter_pets()
            .summary(realm_slug, character_name)
            .await
    }
}
