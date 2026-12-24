pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::CharacterProfessionsSummaryResponse;
use super::WorldOfWarcraftClient;

resource!(CharacterProfessionsApi, character_professions);

impl CharacterProfessionsApi<'_> {
    /// Read primary and secondary professions and their skill tiers.
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterProfessionsSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/professions"),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_professions().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_professions_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterProfessionsSummaryResponse, BlizzardAPIClientError> {
        self.character_professions()
            .summary(realm_slug, character_name)
            .await
    }
}
