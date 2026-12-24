pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{
    CharacterMythicKeystoneProfileIndexResponse, CharacterMythicKeystoneSeasonDetailsResponse,
};
use super::WorldOfWarcraftClient;

resource!(
    CharacterMythicKeystoneProfileApi,
    character_mythic_keystone_profile
);

impl CharacterMythicKeystoneProfileApi<'_> {
    /// Discover seasons available for this character and the current Keystone rating.
    pub async fn index(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterMythicKeystoneProfileIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/mythic-keystone-profile"
                ),
                crate::Namespace::Profile,
            )
            .await
    }

    /// Read the character's runs for a season returned by [Self::index].
    pub async fn mythic_keystone_season_details(
        &self,
        realm_slug: &str,
        character_name: &str,
        season_id: u32,
    ) -> Result<CharacterMythicKeystoneSeasonDetailsResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/mythic-keystone-profile/season/{season_id}"
                ),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_mythic_keystone_profile().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_mythic_keystone_profile_index(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterMythicKeystoneProfileIndexResponse, BlizzardAPIClientError> {
        self.character_mythic_keystone_profile()
            .index(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_mythic_keystone_profile().mythic_keystone_season_details() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_mythic_keystone_season_details(
        &self,
        realm_slug: &str,
        character_name: &str,
        season_id: u32,
    ) -> Result<CharacterMythicKeystoneSeasonDetailsResponse, BlizzardAPIClientError> {
        self.character_mythic_keystone_profile()
            .mythic_keystone_season_details(realm_slug, character_name, season_id)
            .await
    }
}
