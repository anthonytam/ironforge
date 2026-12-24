pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;

// Compatibility names for the former response module.
#[deprecated(note = "Use types::CharacterMediaSummaryResponse instead. Removed in v1.0.0.")]
pub type CharacterMediaSummaryResponse = types::CharacterMediaSummaryResponse;
#[deprecated(note = "Use types::CharacterMediaCharacter instead. Removed in v1.0.0.")]
pub type Character = types::CharacterMediaCharacter;
#[deprecated(note = "Use world_of_warcraft::types::common::Href instead. Removed in v1.0.0.")]
pub type Key = super::types::common::Href;
#[deprecated(note = "Use types::CharacterMediaRealm instead. Removed in v1.0.0.")]
pub type Realm = types::CharacterMediaRealm;
#[deprecated(note = "Use types::CharacterMediaAsset instead. Removed in v1.0.0.")]
pub type Asset = types::CharacterMediaAsset;

resource!(CharacterMediaApi, character_media);

impl CharacterMediaApi<'_> {
    /// Fetch character image assets, including the avatar when available.
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<types::CharacterMediaSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/character-media"),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_media().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_media_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<types::CharacterMediaSummaryResponse, BlizzardAPIClientError> {
        self.character_media()
            .summary(realm_slug, character_name)
            .await
    }
}
