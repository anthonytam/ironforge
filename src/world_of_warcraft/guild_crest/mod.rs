pub mod types;

use super::WorldOfWarcraftClient;
use self::types::GuildCrestComponentsIndexResponse;
use crate::{
    api_client::{ApiRequestHelper, BlizzardAPIClientError},
    world_of_warcraft::guild_crest::types::{
        GuildCrestBorderMedia, GuildCrestEmblemMedia, GuildCrestIndex,
    },
};

resource!(GuildCrestApi, guild_crest, {
    index() -> GuildCrestIndex => get_guild_crest_index;
    border_media(border_id: u32) -> GuildCrestBorderMedia => get_guild_crest_border_media;
    emblem_media(emblem_id: u32) -> GuildCrestEmblemMedia => get_guild_crest_emblem_media;
    components_index() -> GuildCrestComponentsIndexResponse => get_guild_crest_components_index;
});

impl WorldOfWarcraftClient {
    pub async fn get_guild_crest_index(&self) -> Result<GuildCrestIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/guild-crest/index".to_string(), "static")
            .await
    }

    pub async fn get_guild_crest_border_media(
        &self,
        border_id: u32,
    ) -> Result<GuildCrestBorderMedia, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/media/guild-crest/border/{border_id}"),
                "static",
            )
            .await
    }

    pub async fn get_guild_crest_emblem_media(
        &self,
        emblem_id: u32,
    ) -> Result<GuildCrestEmblemMedia, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/media/guild-crest/emblem/{emblem_id}"),
                "static",
            )
            .await
    }

    pub async fn get_guild_crest_components_index(
        &self,
    ) -> Result<GuildCrestComponentsIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                "/data/wow/guild-crest/index".to_string(),
                "static",
            )
            .await
    }
}

#[cfg(test)]
mod tests;
