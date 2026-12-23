pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::CharacterSoulbindsResponse;

resource!(CharacterSoulbindsApi, character_soulbinds, {
    get(realm_slug: &str, character_name: &str) -> CharacterSoulbindsResponse => get_character_soulbinds;
});

impl WorldOfWarcraftClient {
    pub async fn get_character_soulbinds(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterSoulbindsResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/soulbinds"
                ),
                "profile",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
