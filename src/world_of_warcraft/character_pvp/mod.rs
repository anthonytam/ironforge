pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{CharacterPvpBracketStatisticsResponse, CharacterPvpSummaryResponse};
use super::WorldOfWarcraftClient;

resource!(CharacterPvpApi, character_pvp);

impl CharacterPvpApi<'_> {
    /// Read honor totals, map statistics and available PvP bracket links.
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterPvpSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/pvp-summary"),
                crate::Namespace::Profile,
            )
            .await
    }

    /// Read a single bracket's rating and match statistics. Use a bracket slug such as
    /// `3v3`.
    pub async fn bracket_statistics(
        &self,
        realm_slug: &str,
        character_name: &str,
        bracket: &str,
    ) -> Result<CharacterPvpBracketStatisticsResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/pvp-bracket/{bracket}"
                ),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_pvp().summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_pvp_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterPvpSummaryResponse, BlizzardAPIClientError> {
        self.character_pvp()
            .summary(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_pvp().bracket_statistics() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_pvp_bracket_statistics(
        &self,
        realm_slug: &str,
        character_name: &str,
        bracket: &str,
    ) -> Result<CharacterPvpBracketStatisticsResponse, BlizzardAPIClientError> {
        self.character_pvp()
            .bracket_statistics(realm_slug, character_name, bracket)
            .await
    }
}
