pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::{
        CharacterMythicKeystoneProfileIndexResponse, CharacterMythicKeystoneSeasonDetailsResponse,
    };

resource!(CharacterMythicKeystoneProfileApi, character_mythic_keystone_profile, {
    index(realm_slug: &str, character_name: &str) -> CharacterMythicKeystoneProfileIndexResponse => get_character_mythic_keystone_profile_index;
    mythic_keystone_season_details(realm_slug: &str, character_name: &str, season_id: u32) -> CharacterMythicKeystoneSeasonDetailsResponse => get_character_mythic_keystone_season_details;
});

impl WorldOfWarcraftClient {
    pub async fn get_character_mythic_keystone_profile_index(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterMythicKeystoneProfileIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/mythic-keystone-profile"
                ),
                "profile",
            )
            .await
    }

    pub async fn get_character_mythic_keystone_season_details(
        &self,
        realm_slug: &str,
        character_name: &str,
        season_id: u32,
    ) -> Result<CharacterMythicKeystoneSeasonDetailsResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/mythic-keystone-profile/season/{season_id}"
                ),
                "profile",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
