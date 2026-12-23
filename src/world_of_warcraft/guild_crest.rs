use super::{
    WorldOfWarcraftClient,
    types::guild_crest::GuildCrestComponentsIndexResponse,
};
use crate::{
    api_client::{ApiRequestHelper, BlizzardAPIClientError},
    world_of_warcraft::types::guild_crest::{
        GuildCrestBorderMedia, GuildCrestEmblemMedia, GuildCrestIndex,
    },
};

resource!(GuildCrestApi, guild_crest);

impl GuildCrestApi<'_> {
    pub async fn index(&self) -> Result<GuildCrestIndex, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize("/data/wow/guild-crest/index".to_string(), "static")
            .await
    }

    pub async fn border_media(
        &self,
        border_id: u32,
    ) -> Result<GuildCrestBorderMedia, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/data/wow/media/guild-crest/border/{border_id}"),
                "static",
            )
            .await
    }

    pub async fn emblem_media(
        &self,
        emblem_id: u32,
    ) -> Result<GuildCrestEmblemMedia, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/data/wow/media/guild-crest/emblem/{emblem_id}"),
                "static",
            )
            .await
    }

    pub async fn components_index(
        &self,
    ) -> Result<GuildCrestComponentsIndexResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                "/data/wow/guild-crest/index".to_string(),
                "static",
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use guild_crest().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_guild_crest_index(&self) -> Result<GuildCrestIndex, BlizzardAPIClientError> {
        self.guild_crest().index().await
    }

    #[deprecated(
        note = "Use guild_crest().border_media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_guild_crest_border_media(
        &self,
        border_id: u32,
    ) -> Result<GuildCrestBorderMedia, BlizzardAPIClientError> {
        self.guild_crest().border_media(border_id).await
    }

    #[deprecated(
        note = "Use guild_crest().emblem_media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_guild_crest_emblem_media(
        &self,
        emblem_id: u32,
    ) -> Result<GuildCrestEmblemMedia, BlizzardAPIClientError> {
        self.guild_crest().emblem_media(emblem_id).await
    }

    #[deprecated(
        note = "Use guild_crest().components_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_guild_crest_components_index(
        &self,
    ) -> Result<GuildCrestComponentsIndexResponse, BlizzardAPIClientError> {
        self.guild_crest().components_index().await
    }
}

#[cfg(test)]
mod guild_crest_tests {
    use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

    #[tokio::test]
    async fn test_guild_crest_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Guild Crest Functions ===");
        
        let guild_crest_index = client.guild_crest().components_index().await;
        print_error(&guild_crest_index, "get_guild_crest_components_index");

        let guild_crest_index = guild_crest_index.unwrap();
        let guild_crest_border = guild_crest_index.borders.first().unwrap();
        let result = client.guild_crest().border_media(guild_crest_border.id).await;
        print_error(&result, "get_guild_crest_border_media");
        
        let guild_crest_emblem = guild_crest_index.emblems.first().unwrap();
        let result = client.guild_crest().emblem_media(guild_crest_emblem.id).await;
        print_error(&result, "get_guild_crest_emblem_media");

    }
}   