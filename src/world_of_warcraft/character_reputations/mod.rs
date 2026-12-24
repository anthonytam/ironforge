pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::CharacterReputationsSummaryResponse;
use super::WorldOfWarcraftClient;

resource!(CharacterReputationsApi, character_reputations);

impl CharacterReputationsApi<'_> {
    /// Read faction standings, including renown or paragon progress when available.
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterReputationsSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/reputations"),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_reputations().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_reputations_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterReputationsSummaryResponse, BlizzardAPIClientError> {
        self.character_reputations()
            .summary(realm_slug, character_name)
            .await
    }
}
