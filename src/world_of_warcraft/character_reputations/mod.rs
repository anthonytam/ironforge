pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::CharacterReputationsSummaryResponse;

resource!(CharacterReputationsApi, character_reputations, {
    summary(realm_slug: &str, character_name: &str) -> CharacterReputationsSummaryResponse => get_character_reputations_summary;
});

impl WorldOfWarcraftClient {
    pub async fn get_character_reputations_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterReputationsSummaryResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/reputations"
                ),
                "profile",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
