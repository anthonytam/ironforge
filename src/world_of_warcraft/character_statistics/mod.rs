pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::CharacterStatisticsSummaryResponse;
use super::WorldOfWarcraftClient;

resource!(CharacterStatisticsApi, character_statistics);

impl CharacterStatisticsApi<'_> {
    /// Read attributes, combat ratings and weapon statistics.
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterStatisticsSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/statistics"),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_statistics().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_statistics_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterStatisticsSummaryResponse, BlizzardAPIClientError> {
        self.character_statistics()
            .summary(realm_slug, character_name)
            .await
    }
}
