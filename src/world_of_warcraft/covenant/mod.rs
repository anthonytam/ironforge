pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::*;
use super::WorldOfWarcraftClient;

resource!(CovenantApi, covenants);

impl CovenantApi<'_> {
    /// Fetch a conduit and its ranks.
    pub async fn conduit(
        &self,
        conduit_id: u32,
    ) -> Result<ConduitResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/covenant/conduit/{conduit_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List available conduits.
    pub async fn conduit_index(&self) -> Result<ConduitIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/covenant/conduit/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch a covenant and its abilities.
    pub async fn get(&self, covenant_id: u32) -> Result<CovenantResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/covenant/{covenant_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List Shadowlands covenants.
    pub async fn index(&self) -> Result<CovenantIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/covenant/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch covenant media assets.
    pub async fn media(
        &self,
        covenant_id: u32,
    ) -> Result<CovenantMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/covenant/{covenant_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch a soulbind and its talent tree link.
    pub async fn soulbind(
        &self,
        soulbind_id: u32,
    ) -> Result<SoulbindResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/covenant/soulbind/{soulbind_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List the available soulbinds.
    pub async fn soulbind_index(&self) -> Result<SoulbindIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/covenant/soulbind/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use covenants().conduit() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_conduit(
        &self,
        conduit_id: u32,
    ) -> Result<ConduitResponse, BlizzardAPIClientError> {
        self.covenants().conduit(conduit_id).await
    }

    #[deprecated(
        note = "Use covenants().conduit_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_conduit_index(&self) -> Result<ConduitIndexResponse, BlizzardAPIClientError> {
        self.covenants().conduit_index().await
    }

    #[deprecated(note = "Use covenants().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_covenant(
        &self,
        covenant_id: u32,
    ) -> Result<CovenantResponse, BlizzardAPIClientError> {
        self.covenants().get(covenant_id).await
    }

    #[deprecated(note = "Use covenants().index() instead. This method will be removed in v1.0.0.")]
    pub async fn get_covenant_index(
        &self,
    ) -> Result<CovenantIndexResponse, BlizzardAPIClientError> {
        self.covenants().index().await
    }

    #[deprecated(note = "Use covenants().media() instead. This method will be removed in v1.0.0.")]
    pub async fn get_covenant_media(
        &self,
        covenant_id: u32,
    ) -> Result<CovenantMediaResponse, BlizzardAPIClientError> {
        self.covenants().media(covenant_id).await
    }

    #[deprecated(
        note = "Use covenants().soulbind() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_soulbind(
        &self,
        soulbind_id: u32,
    ) -> Result<SoulbindResponse, BlizzardAPIClientError> {
        self.covenants().soulbind(soulbind_id).await
    }

    #[deprecated(
        note = "Use covenants().soulbind_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_soulbind_index(
        &self,
    ) -> Result<SoulbindIndexResponse, BlizzardAPIClientError> {
        self.covenants().soulbind_index().await
    }
}
