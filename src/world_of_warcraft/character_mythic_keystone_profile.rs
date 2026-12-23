use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{
    WorldOfWarcraftClient,
    types::character_mythic_keystone_profile::{
        CharacterMythicKeystoneProfileIndexResponse, CharacterMythicKeystoneSeasonDetailsResponse,
    },
};

resource!(CharacterMythicKeystoneProfileApi, character_mythic_keystone_profile);

impl CharacterMythicKeystoneProfileApi<'_> {
    pub async fn index(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterMythicKeystoneProfileIndexResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/mythic-keystone-profile"
                ),
                "profile",
            )
            .await
    }

    pub async fn mythic_keystone_season_details(
        &self,
        realm_slug: &str,
        character_name: &str,
        season_id: u32,
    ) -> Result<CharacterMythicKeystoneSeasonDetailsResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/mythic-keystone-profile/season/{season_id}"
                ),
                "profile",
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_mythic_keystone_profile().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_mythic_keystone_profile_index(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterMythicKeystoneProfileIndexResponse, BlizzardAPIClientError> {
        self.character_mythic_keystone_profile()
            .index(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_mythic_keystone_profile().mythic_keystone_season_details() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_mythic_keystone_season_details(
        &self,
        realm_slug: &str,
        character_name: &str,
        season_id: u32,
    ) -> Result<CharacterMythicKeystoneSeasonDetailsResponse, BlizzardAPIClientError> {
        self.character_mythic_keystone_profile()
            .mythic_keystone_season_details(realm_slug, character_name, season_id)
            .await
    }
}

#[cfg(test)]
mod character_mythic_keystone_profile_tests {
    use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

    #[tokio::test]
    async fn test_character_mythic_keystone_profile_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Character Mythic Keystone Profile Functions ===");
        
        let keystone_index = client.character_mythic_keystone_profile().index("zuljin", "panchäm").await;
        print_error(&keystone_index, "get_character_mythic_keystone_profile_index");

        let season_id = keystone_index.unwrap().seasons.first().unwrap().id;
        let season_details = client.character_mythic_keystone_profile().mythic_keystone_season_details("zuljin", "panchäm", season_id).await;
        print_error(&season_details, "get_character_mythic_keystone_season_details");
    }
}