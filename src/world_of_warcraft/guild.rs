use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{WorldOfWarcraftClient, types::guild::*};

resource!(GuildApi, guilds);

impl GuildApi<'_> {
    pub async fn get(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/data/wow/guild/{realm_slug}/{name_slug}"),
                "profile",
            )
            .await
    }

    pub async fn activity(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildActivityResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/data/wow/guild/{realm_slug}/{name_slug}/activity"),
                "profile",
            )
            .await
    }

    pub async fn achievements(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildAchievementsResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/data/wow/guild/{realm_slug}/{name_slug}/achievements"),
                "profile",
            )
            .await
    }

    pub async fn roster(
        &self,
        realm_slug: &str,
        name_slug: &str,
    ) -> Result<GuildRosterResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/data/wow/guild/{realm_slug}/{name_slug}/roster"),
                "profile",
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

#[cfg(test)]
mod guild_tests {
    use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

    #[tokio::test]
    async fn test_guild_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Guild Functions ===");
        
        let result = client.guilds().get("zuljin", "all-bread-no-meat").await;
        print_error(&result, "get_guild");
        
        let result = client.guilds().activity("zuljin", "all-bread-no-meat").await;
        print_error(&result, "get_guild_activity");
        
        let result = client.guilds().achievements("zuljin", "all-bread-no-meat").await;
        print_error(&result, "get_guild_achievements");
        
        let result = client.guilds().roster("zuljin", "all-bread-no-meat").await;
        print_error(&result, "get_guild_roster");
    }
}   