pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::CharacterSpecializationsSummaryResponse;
use super::WorldOfWarcraftClient;

resource!(CharacterSpecializationsApi, character_specializations);

impl CharacterSpecializationsApi<'_> {
    /// Read specializations, loadouts and chosen class, specialization and hero
    /// talents.
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterSpecializationsSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/specializations"),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_specializations().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_specializations_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterSpecializationsSummaryResponse, BlizzardAPIClientError> {
        self.character_specializations()
            .summary(realm_slug, character_name)
            .await
    }
}
