pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::{CharacterProfileResponse, CharacterProfileStatusResponse};

resource!(CharacterProfileApi, character_profile);

impl CharacterProfileApi<'_> {
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterProfileResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}"),
                crate::Namespace::Profile,
            )
            .await
    }

    pub async fn status(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterProfileStatusResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/status"
                ),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_profile().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_profile_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterProfileResponse, BlizzardAPIClientError> {
        self.character_profile()
            .summary(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_profile().status() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_profile_status(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterProfileStatusResponse, BlizzardAPIClientError> {
        self.character_profile()
            .status(realm_slug, character_name)
            .await
    }
}

#[cfg(test)]
mod tests;
