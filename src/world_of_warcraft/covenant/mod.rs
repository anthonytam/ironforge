pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::*;

resource!(CovenantApi, covenants, {
    conduit(conduit_id: u32) -> ConduitResponse => get_conduit;
    conduit_index() -> ConduitIndexResponse => get_conduit_index;
    get(covenant_id: u32) -> CovenantResponse => get_covenant;
    index() -> CovenantIndexResponse => get_covenant_index;
    media(covenant_id: u32) -> CovenantMediaResponse => get_covenant_media;
    soulbind(soulbind_id: u32) -> SoulbindResponse => get_soulbind;
    soulbind_index() -> SoulbindIndexResponse => get_soulbind_index;
});

impl WorldOfWarcraftClient {
    pub async fn get_conduit(
        &self,
        conduit_id: u32,
    ) -> Result<ConduitResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/covenant/conduit/{conduit_id}"),
                "static",
            )
            .await
    }

    pub async fn get_conduit_index(&self) -> Result<ConduitIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/covenant/conduit/index".to_string(), "static")
            .await
    }

    pub async fn get_covenant(
        &self,
        covenant_id: u32,
    ) -> Result<CovenantResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/covenant/{covenant_id}"), "static")
            .await
    }

    pub async fn get_covenant_index(&self) -> Result<CovenantIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/covenant/index".to_string(), "static")
            .await
    }

    pub async fn get_covenant_media(
        &self,
        covenant_id: u32,
    ) -> Result<CovenantMediaResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/media/covenant/{covenant_id}"),
                "static",
            )
            .await
    }

    pub async fn get_soulbind(
        &self,
        soulbind_id: u32,
    ) -> Result<SoulbindResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/covenant/soulbind/{soulbind_id}"),
                "static",
            )
            .await
    }

    pub async fn get_soulbind_index(&self) -> Result<SoulbindIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/covenant/soulbind/index".to_string(), "static")
            .await
    }
}

#[cfg(test)]
mod tests;
