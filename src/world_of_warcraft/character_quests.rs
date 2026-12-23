use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{
    WorldOfWarcraftClient,
    types::character_quests::{CharacterCompletedQuestsResponse, CharacterQuestsResponse},
};

resource!(CharacterQuestsApi, character_quests);

impl CharacterQuestsApi<'_> {
    pub async fn get(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterQuestsResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/quests"
                ),
                "profile",
            )
            .await
    }

    pub async fn completed_quests(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterCompletedQuestsResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/quests/completed"
                ),
                "profile",
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_quests().get() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_quests(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterQuestsResponse, BlizzardAPIClientError> {
        self.character_quests()
            .get(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_quests().completed_quests() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_completed_quests(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterCompletedQuestsResponse, BlizzardAPIClientError> {
        self.character_quests()
            .completed_quests(realm_slug, character_name)
            .await
    }
}

#[cfg(test)]
mod character_quests_tests {
    use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

    #[tokio::test]
    async fn test_character_quests_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Character Quests Functions ===");
        
        let result = client.character_quests().get("zuljin", "panchäm").await;
        print_error(&result, "get_character_quests");

        let result = client.character_quests().completed_quests("zuljin", "panchäm").await;
        print_error(&result, "get_character_completed_quests");
    }
}