pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::{
        CharacterDungeonsResponse, CharacterEncountersSummaryResponse, CharacterRaidsResponse,
    };

resource!(CharacterEncountersApi, character_encounters, {
    summary(realm_slug: &str, character_name: &str) -> CharacterEncountersSummaryResponse => get_character_encounters_summary;
    dungeons(realm_slug: &str, character_name: &str) -> CharacterDungeonsResponse => get_character_dungeons;
    raids(realm_slug: &str, character_name: &str) -> CharacterRaidsResponse => get_character_raids;
});

impl WorldOfWarcraftClient {
    pub async fn get_character_encounters_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterEncountersSummaryResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/encounters"
                ),
                "profile",
            )
            .await
    }

    pub async fn get_character_dungeons(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterDungeonsResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/encounters/dungeons"
                ),
                "profile",
            )
            .await
    }

    pub async fn get_character_raids(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterRaidsResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/encounters/raids"
                ),
                "profile",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
