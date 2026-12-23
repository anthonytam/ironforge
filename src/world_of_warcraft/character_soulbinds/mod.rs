pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::CharacterSoulbindsResponse;

resource!(CharacterSoulbindsApi, character_soulbinds);

impl CharacterSoulbindsApi<'_> {
    pub async fn get(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterSoulbindsResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/soulbinds"
                ),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_soulbinds().get() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_soulbinds(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterSoulbindsResponse, BlizzardAPIClientError> {
        self.character_soulbinds()
            .get(realm_slug, character_name)
            .await
    }
}

#[cfg(test)]
mod tests;
