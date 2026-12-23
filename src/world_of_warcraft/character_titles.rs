use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{WorldOfWarcraftClient, types::character_titles::CharacterTitlesSummaryResponse};

resource!(CharacterTitlesApi, character_titles);

impl CharacterTitlesApi<'_> {
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterTitlesSummaryResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/titles"
                ),
                "profile",
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_titles().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_titles_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterTitlesSummaryResponse, BlizzardAPIClientError> {
        self.character_titles()
            .summary(realm_slug, character_name)
            .await
    }
}

#[cfg(test)]
mod character_titles_tests {
    use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

    #[tokio::test]
    async fn test_character_titles_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Character Titles Functions ===");
        
        let result = client.character_titles().summary("zuljin", "panchäm").await;
        print_error(&result, "get_character_titles_summary");
    }
}   