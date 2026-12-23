pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::CharacterTitlesSummaryResponse;

resource!(CharacterTitlesApi, character_titles, {
    summary(realm_slug: &str, character_name: &str) -> CharacterTitlesSummaryResponse => get_character_titles_summary;
});

impl WorldOfWarcraftClient {
    pub async fn get_character_titles_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterTitlesSummaryResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/titles"
                ),
                "profile",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
