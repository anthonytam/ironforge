pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::*;
use super::WorldOfWarcraftClient;

resource!(GuildApi, guilds);

impl GuildApi<'_> {
    /// Read a guild summary by realm and guild slug. Use [Self::roster] to load the
    /// members.
    pub async fn get(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/guild/{realm_slug}/{name_slug}"),
                crate::Namespace::Profile,
            )
            .await
    }

    /// Read recent guild events. Event-specific fields vary with the activity type.
    pub async fn activity(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildActivityResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/guild/{realm_slug}/{name_slug}/activity"),
                crate::Namespace::Profile,
            )
            .await
    }

    /// Read guild achievement progress and recent completions.
    pub async fn achievements(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildAchievementsResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/guild/{realm_slug}/{name_slug}/achievements"),
                crate::Namespace::Profile,
            )
            .await
    }

    /// List guild members with rank and character references.
    pub async fn roster(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildRosterResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/guild/{realm_slug}/{name_slug}/roster"),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use guilds().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_guild(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildResponse, BlizzardAPIClientError> {
        self.guilds().get(realm_slug, name_slug).await
    }

    #[deprecated(note = "Use guilds().activity() instead. This method will be removed in v1.0.0.")]
    pub async fn get_guild_activity(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildActivityResponse, BlizzardAPIClientError> {
        self.guilds().activity(realm_slug, name_slug).await
    }

    #[deprecated(
        note = "Use guilds().achievements() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_guild_achievements(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildAchievementsResponse, BlizzardAPIClientError> {
        self.guilds().achievements(realm_slug, name_slug).await
    }

    #[deprecated(note = "Use guilds().roster() instead. This method will be removed in v1.0.0.")]
    pub async fn get_guild_roster(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildRosterResponse, BlizzardAPIClientError> {
        self.guilds().roster(realm_slug, name_slug).await
    }
}
