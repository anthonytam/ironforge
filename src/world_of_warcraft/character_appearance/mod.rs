pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};


use super::WorldOfWarcraftClient;

mod response;
pub use response::*;

resource!(CharacterAppearanceApi, character_appearance);

impl CharacterAppearanceApi<'_> {
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterAppearanceSummaryResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/appearance"
                ),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_appearance().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_appearance_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterAppearanceSummaryResponse, BlizzardAPIClientError> {
        self.character_appearance()
            .summary(realm_slug, character_name)
            .await
    }
}

#[cfg(test)]
mod tests;
