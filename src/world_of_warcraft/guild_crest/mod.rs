pub mod types;

use self::types::GuildCrestComponentsIndexResponse;
use super::WorldOfWarcraftClient;
use crate::{
    api_client::{ApiRequestHelper, BlizzardAPIClientError},
    world_of_warcraft::guild_crest::types::{
        GuildCrestBorderMedia, GuildCrestEmblemMedia, GuildCrestIndex,
    },
};

resource!(GuildCrestApi, guild_crest);

impl GuildCrestApi<'_> {
    /// List crest emblems. Use [Self::components_index] for the full component catalog.
    pub async fn index(&self) -> Result<GuildCrestIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/guild-crest/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch border artwork by border ID.
    pub async fn border_media(
        &self,
        border_id: u32,
    ) -> Result<GuildCrestBorderMedia, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/guild-crest/border/{border_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch emblem artwork by emblem ID.
    pub async fn emblem_media(
        &self,
        emblem_id: u32,
    ) -> Result<GuildCrestEmblemMedia, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/guild-crest/emblem/{emblem_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Read emblems, borders and available crest colors from the crest index.
    pub async fn components_index(
        &self,
    ) -> Result<GuildCrestComponentsIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/guild-crest/index".to_string(),
                crate::Namespace::Static,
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
