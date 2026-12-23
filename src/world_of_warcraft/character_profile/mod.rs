pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::{CharacterProfileResponse, CharacterProfileStatusResponse};

resource!(CharacterProfileApi, character_profile, {
    summary(realm_slug: &str, character_name: &str) -> CharacterProfileResponse => get_character_profile_summary;
    status(realm_slug: &str, character_name: &str) -> CharacterProfileStatusResponse => get_character_profile_status;
});

impl WorldOfWarcraftClient {
    pub async fn get_character_profile_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterProfileResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}"),
                "profile",
            )
            .await
    }

    pub async fn get_character_profile_status(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterProfileStatusResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/status"
                ),
                "profile",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
