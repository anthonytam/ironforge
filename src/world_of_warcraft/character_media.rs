use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};
use serde::{Deserialize, Serialize};

use super::WorldOfWarcraftClient;

// TODO: Move these to types
#[derive(Debug, Deserialize, Serialize)]
pub struct CharacterMediaSummaryResponse {
    pub character: Character,
    pub assets: Vec<Asset>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Character {
    pub key: Key,
    pub name: String,
    pub id: u32,
    pub realm: Realm,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Key {
    pub href: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Realm {
    pub key: Key,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Asset {
    pub key: String,
    pub value: String,
    #[serde(rename = "file_data_id")]
    pub file_data_id: u32,
}

resource!(CharacterMediaApi, character_media);

impl CharacterMediaApi<'_> {
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterMediaSummaryResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/character-media"
                ),
                "profile",
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_media().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_media_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterMediaSummaryResponse, BlizzardAPIClientError> {
        self.character_media()
            .summary(realm_slug, character_name)
            .await
    }
}

#[cfg(test)]
mod character_media_tests {
    use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

    #[tokio::test]
    async fn test_character_media_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Character Media Functions ===");
        
        let result = client.character_media().summary("zuljin", "panchäm").await;
        print_error(&result, "get_character_media_summary");
    }
}