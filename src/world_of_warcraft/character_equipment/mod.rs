pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::CharacterEquipmentSummaryResponse;

resource!(CharacterEquipmentApi, character_equipment, {
    summary(realm_slug: &str, character_name: &str) -> CharacterEquipmentSummaryResponse => get_character_equipment_summary;
});

impl WorldOfWarcraftClient {
    pub async fn get_character_equipment_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterEquipmentSummaryResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/equipment"
                ),
                "profile",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
