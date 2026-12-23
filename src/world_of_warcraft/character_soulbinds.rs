use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{WorldOfWarcraftClient, types::character_soulbinds::CharacterSoulbindsResponse};

resource!(CharacterSoulbindsApi, character_soulbinds);

impl CharacterSoulbindsApi<'_> {
    pub async fn get(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterSoulbindsResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/soulbinds"
                ),
                "profile",
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_soulbinds().get() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_soulbinds(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterSoulbindsResponse, BlizzardAPIClientError> {
        self.character_soulbinds()
            .get(realm_slug, character_name)
            .await
    }
}

#[cfg(test)]
mod character_soulbinds_tests {
    use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

    #[tokio::test]
    async fn test_character_soulbinds_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Character Soulbinds Functions ===");
        
        let result = client.character_soulbinds().get("zuljin", "panchäm").await;
        print_error(&result, "get_character_soulbinds");
    }
}