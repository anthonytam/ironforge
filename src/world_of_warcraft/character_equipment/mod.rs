pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::CharacterEquipmentSummaryResponse;
use super::WorldOfWarcraftClient;

resource!(CharacterEquipmentApi, character_equipment);

impl CharacterEquipmentApi<'_> {
    /// Read equipped items, sockets, transmogrifications and set bonuses.
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterEquipmentSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/equipment"),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_equipment().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_equipment_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterEquipmentSummaryResponse, BlizzardAPIClientError> {
        self.character_equipment()
            .summary(realm_slug, character_name)
            .await
    }
}
