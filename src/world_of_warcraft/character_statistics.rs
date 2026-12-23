use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{
    WorldOfWarcraftClient, types::character_statistics::CharacterStatisticsSummaryResponse,
};

resource!(CharacterStatisticsApi, character_statistics);

impl CharacterStatisticsApi<'_> {
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterStatisticsSummaryResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/statistics"
                ),
                "profile",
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

#[cfg(test)]
mod character_statistics_tests {
    use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

    #[tokio::test]
    async fn test_character_statistics_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Character Statistics Functions ===");
        
        let result = client.character_statistics().summary("zuljin", "panchäm").await;
        print_error(&result, "get_character_statistics_summary");
    }
}