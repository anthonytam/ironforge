pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{CharacterAchievementStatisticsResponse, CharacterAchievementsSummaryResponse};
use super::WorldOfWarcraftClient;

resource!(CharacterAchievementsApi, character_achievements);

impl CharacterAchievementsApi<'_> {
    /// Read earned achievements, category progress and recent events.
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterAchievementsSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/achievements"),
                crate::Namespace::Profile,
            )
            .await
    }

    /// Read nested statistic categories and their recorded quantities.
    pub async fn statistics(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterAchievementStatisticsResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/achievements/statistics"
                ),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_achievements().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_achievements_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterAchievementsSummaryResponse, BlizzardAPIClientError> {
        self.character_achievements()
            .summary(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_achievements().statistics() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_achievement_statistics(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterAchievementStatisticsResponse, BlizzardAPIClientError> {
        self.character_achievements()
            .statistics(realm_slug, character_name)
            .await
    }
}
