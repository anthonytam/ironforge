pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::*;

resource!(GuildApi, guilds, {
    get(realm_slug: &str, name_slug: &str) -> GuildResponse => get_guild;
    activity(realm_slug: &str, name_slug: &str) -> GuildActivityResponse => get_guild_activity;
    achievements(realm_slug: &str, name_slug: &str) -> GuildAchievementsResponse => get_guild_achievements;
    roster(realm_slug: &str, name_slug: &str) -> GuildRosterResponse => get_guild_roster;
});

impl WorldOfWarcraftClient {
    pub async fn get_guild(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/guild/{realm_slug}/{name_slug}"),
                "profile",
            )
            .await
    }

    pub async fn get_guild_activity(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildActivityResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/guild/{realm_slug}/{name_slug}/activity"),
                "profile",
            )
            .await
    }

    pub async fn get_guild_achievements(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildAchievementsResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/guild/{realm_slug}/{name_slug}/achievements"),
                "profile",
            )
            .await
    }

    pub async fn get_guild_roster(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildRosterResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/guild/{realm_slug}/{name_slug}/roster"),
                "profile",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
