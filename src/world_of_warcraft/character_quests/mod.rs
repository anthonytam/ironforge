pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::{CharacterCompletedQuestsResponse, CharacterQuestsResponse};

resource!(CharacterQuestsApi, character_quests, {
    get(realm_slug: &str, character_name: &str) -> CharacterQuestsResponse => get_character_quests;
    completed_quests(realm_slug: &str, character_name: &str) -> CharacterCompletedQuestsResponse => get_character_completed_quests;
});

impl WorldOfWarcraftClient {
    pub async fn get_character_quests(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterQuestsResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/quests"
                ),
                "profile",
            )
            .await
    }

    pub async fn get_character_completed_quests(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterCompletedQuestsResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/quests/completed"
                ),
                "profile",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
