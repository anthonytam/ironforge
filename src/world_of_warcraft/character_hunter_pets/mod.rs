pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};


use super::WorldOfWarcraftClient;

mod response;
pub use response::*;

resource!(CharacterHunterPetsApi, character_hunter_pets, {
    summary(realm_slug: &str, character_name: &str) -> CharacterHunterPetsSummaryResponse => get_character_hunter_pets_summary;
});

impl WorldOfWarcraftClient {
    pub async fn get_character_hunter_pets_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterHunterPetsSummaryResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/hunter-pets"
                ),
                "profile",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
