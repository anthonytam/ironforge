use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{
    WorldOfWarcraftClient,
    types::character_achievements::{
        CharacterAchievementStatisticsResponse, CharacterAchievementsSummaryResponse,
    },
};

resource!(CharacterAchievementsApi, character_achievements);

impl CharacterAchievementsApi<'_> {
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterAchievementsSummaryResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/achievements"
                ),
                "profile",
            )
            .await
    }

    pub async fn statistics(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterAchievementStatisticsResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/achievements/statistics"
                ),
                "profile",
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

#[cfg(test)]
mod character_achievements_tests {
    use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

    #[tokio::test]
    async fn test_character_achievements_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Character Achievements Functions ===");
        
        let result = client.character_achievements().summary("zuljin", "panchäm").await;
        print_error(&result, "get_character_achievements_summary");
        
        let result = client.character_achievements().statistics("zuljin", "panchäm").await;
        print_error(&result, "get_character_achievement_statistics");
    }
}