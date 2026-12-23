pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::CharacterSpecializationsSummaryResponse;

resource!(CharacterSpecializationsApi, character_specializations, {
    summary(realm_slug: &str, character_name: &str) -> CharacterSpecializationsSummaryResponse => get_character_specializations_summary;
});

impl WorldOfWarcraftClient {
    pub async fn get_character_specializations_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterSpecializationsSummaryResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/specializations"
                ),
                "profile",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
