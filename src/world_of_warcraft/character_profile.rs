use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{
    WorldOfWarcraftClient,
    types::character_profile::{CharacterProfileResponse, CharacterProfileStatusResponse},
};

resource!(CharacterProfileApi, character_profile);

impl CharacterProfileApi<'_> {
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterProfileResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}"),
                "profile",
            )
            .await
    }

    pub async fn status(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterProfileStatusResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/status"
                ),
                "profile",
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_profile().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_profile_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterProfileResponse, BlizzardAPIClientError> {
        self.character_profile()
            .summary(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_profile().status() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_profile_status(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterProfileStatusResponse, BlizzardAPIClientError> {
        self.character_profile()
            .status(realm_slug, character_name)
            .await
    }
}

#[cfg(test)]
mod character_profile_tests {
    use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

    #[tokio::test]
    async fn test_character_profile_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Character Profile Functions ===");
        
        let result = client.character_profile().summary("zuljin", "panchäm").await;
        print_error(&result, "get_character_profile_summary");

        let result = client.character_profile().status("zuljin", "panchäm").await;
        print_error(&result, "get_character_profile_status");
    }
}