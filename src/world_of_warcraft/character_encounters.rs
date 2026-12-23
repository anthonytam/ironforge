use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{
    WorldOfWarcraftClient,
    types::character_encounters::{
        CharacterDungeonsResponse, CharacterEncountersSummaryResponse, CharacterRaidsResponse,
    },
};

resource!(CharacterEncountersApi, character_encounters);

impl CharacterEncountersApi<'_> {
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterEncountersSummaryResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/encounters"
                ),
                "profile",
            )
            .await
    }

    pub async fn dungeons(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterDungeonsResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/encounters/dungeons"
                ),
                "profile",
            )
            .await
    }

    pub async fn raids(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterRaidsResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/encounters/raids"
                ),
                "profile",
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_encounters().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_encounters_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterEncountersSummaryResponse, BlizzardAPIClientError> {
        self.character_encounters()
            .summary(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_encounters().dungeons() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_dungeons(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterDungeonsResponse, BlizzardAPIClientError> {
        self.character_encounters()
            .dungeons(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_encounters().raids() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_raids(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterRaidsResponse, BlizzardAPIClientError> {
        self.character_encounters()
            .raids(realm_slug, character_name)
            .await
    }
}

#[cfg(test)]
mod character_encounters_tests {
    use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

    #[tokio::test]
    async fn test_character_collections_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Character Encounters Functions ===");
        
        let result = client.character_encounters().summary("zuljin", "panchäm").await;
        print_error(&result, "get_character_encounters_summary");

        let result = client.character_encounters().dungeons("zuljin", "panchäm").await;
        print_error(&result, "get_character_dungeons");

        let result = client.character_encounters().raids("zuljin", "panchäm").await;
        print_error(&result, "get_character_raids");
    }
}