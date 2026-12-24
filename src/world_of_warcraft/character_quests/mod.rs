pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{CharacterCompletedQuestsResponse, CharacterQuestsResponse};
use super::WorldOfWarcraftClient;

resource!(CharacterQuestsApi, character_quests);

impl CharacterQuestsApi<'_> {
    /// Read quests in progress and the link to completed quests.
    pub async fn get(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterQuestsResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/quests"),
                crate::Namespace::Profile,
            )
            .await
    }

    /// List completed quests for the character.
    pub async fn completed_quests(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterCompletedQuestsResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/quests/completed"),
                crate::Namespace::Profile,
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
