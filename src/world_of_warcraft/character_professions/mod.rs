pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::CharacterProfessionsSummaryResponse;

resource!(CharacterProfessionsApi, character_professions, {
    summary(realm_slug: &str, character_name: &str) -> CharacterProfessionsSummaryResponse => get_character_professions_summary;
});

impl WorldOfWarcraftClient {
    pub async fn get_character_professions_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterProfessionsSummaryResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/professions"
                ),
                "profile",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
