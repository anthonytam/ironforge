pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;

// Compatibility names for the former response module.
#[deprecated(note = "Use types::CharacterAppearanceSummaryResponse instead. Removed in v1.0.0.")]
pub type CharacterAppearanceSummaryResponse = types::CharacterAppearanceSummaryResponse;
#[deprecated(note = "Use types::CharacterAppearanceCharacter instead. Removed in v1.0.0.")]
pub type Character = types::CharacterAppearanceCharacter;
#[deprecated(note = "Use world_of_warcraft::types::common::Href instead. Removed in v1.0.0.")]
pub type Key = super::types::common::Href;
#[deprecated(note = "Use types::CharacterAppearanceRealm instead. Removed in v1.0.0.")]
pub type Realm = types::CharacterAppearanceRealm;
#[deprecated(note = "Use types::CharacterAppearanceItem instead. Removed in v1.0.0.")]
pub type Item = types::CharacterAppearanceItem;
#[deprecated(note = "Use types::CharacterAppearanceItemInfo instead. Removed in v1.0.0.")]
pub type ItemSummary = types::CharacterAppearanceItemInfo;
#[deprecated(note = "Use types::CharacterAppearanceItemSlot instead. Removed in v1.0.0.")]
pub type Slot = types::CharacterAppearanceItemSlot;
#[deprecated(note = "Use types::CharacterAppearanceItemAppearance instead. Removed in v1.0.0.")]
pub type ItemAppearance = types::CharacterAppearanceItemAppearance;
#[deprecated(note = "Use types::CharacterAppearanceItemTransmog instead. Removed in v1.0.0.")]
pub type Transmog = types::CharacterAppearanceItemTransmog;

resource!(CharacterAppearanceApi, character_appearance);

impl CharacterAppearanceApi<'_> {
    /// Read the character's visible equipment and customization choices.
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<types::CharacterAppearanceSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/appearance"),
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
    ) -> Result<types::CharacterAppearanceSummaryResponse, BlizzardAPIClientError> {
        self.character_appearance()
            .summary(realm_slug, character_name)
            .await
    }
}
