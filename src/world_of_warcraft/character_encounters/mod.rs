pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{
    CharacterDungeonsResponse, CharacterEncountersSummaryResponse, CharacterRaidsResponse,
};
use super::WorldOfWarcraftClient;

resource!(CharacterEncountersApi, character_encounters);

impl CharacterEncountersApi<'_> {
    /// Discover links to dungeon and raid progress.
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterEncountersSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/encounters"),
                crate::Namespace::Profile,
            )
            .await
    }

    /// Read the character's dungeon progress by expansion and difficulty.
    pub async fn dungeons(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterDungeonsResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/encounters/dungeons"),
                crate::Namespace::Profile,
            )
            .await
    }

    /// Read the character's raid encounters by expansion and difficulty.
    pub async fn raids(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterRaidsResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/encounters/raids"),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_encounters().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_encounters_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterEncountersSummaryResponse, BlizzardAPIClientError> {
        self.character_encounters()
            .summary(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_encounters().dungeons() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_dungeons(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterDungeonsResponse, BlizzardAPIClientError> {
        self.character_encounters()
            .dungeons(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_encounters().raids() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_raids(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterRaidsResponse, BlizzardAPIClientError> {
        self.character_encounters()
            .raids(realm_slug, character_name)
            .await
    }
}
