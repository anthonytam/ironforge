pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};


use super::WorldOfWarcraftClient;

mod response;
pub use response::*;

resource!(CharacterMediaApi, character_media, {
    summary(realm_slug: &str, character_name: &str) -> CharacterMediaSummaryResponse => get_character_media_summary;
});

impl WorldOfWarcraftClient {
    pub async fn get_character_media_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterMediaSummaryResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/character-media"
                ),
                "profile",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
