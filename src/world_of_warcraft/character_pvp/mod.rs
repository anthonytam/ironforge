pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::{CharacterPvpBracketStatisticsResponse, CharacterPvpSummaryResponse};

resource!(CharacterPvpApi, character_pvp, {
    summary(realm_slug: &str, character_name: &str) -> CharacterPvpSummaryResponse => get_character_pvp_summary;
    bracket_statistics(realm_slug: &str, character_name: &str, bracket: &str) -> CharacterPvpBracketStatisticsResponse => get_character_pvp_bracket_statistics;
});

impl WorldOfWarcraftClient {
    pub async fn get_character_pvp_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterPvpSummaryResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/pvp-summary"
                ),
                "profile",
            )
            .await
    }

    pub async fn get_character_pvp_bracket_statistics(
        &self,
        realm_slug: &str,
        character_name: &str,
        bracket: &str,
    ) -> Result<CharacterPvpBracketStatisticsResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/pvp-bracket/{bracket}"
                ),
                "profile",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
