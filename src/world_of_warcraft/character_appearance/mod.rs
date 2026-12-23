pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};


use super::WorldOfWarcraftClient;

mod response;
pub use response::*;

resource!(CharacterAppearanceApi, character_appearance, {
    summary(realm_slug: &str, character_name: &str) -> CharacterAppearanceSummaryResponse => get_character_appearance_summary;
});

impl WorldOfWarcraftClient {
    pub async fn get_character_appearance_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterAppearanceSummaryResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/appearance"
                ),
                "profile",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
