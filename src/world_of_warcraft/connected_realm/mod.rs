pub mod types;

use self::types::{ConnectedRealm, ConnectedRealmsIndex};
use super::WorldOfWarcraftClient;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(ConnectedRealmApi, connected_realms);

impl ConnectedRealmApi<'_> {
    pub async fn index(&self) -> Result<ConnectedRealmsIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/connected-realm/index".to_string(),
                crate::Namespace::Dynamic,
            )
            .await
    }

    pub async fn get(&self, id: u32) -> Result<ConnectedRealm, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/connected-realm/{id}"),
                crate::Namespace::Dynamic,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use connected_realms().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_connected_realms_index(
        &self,
    ) -> Result<ConnectedRealmsIndex, BlizzardAPIClientError> {
        self.connected_realms().index().await
    }

    #[deprecated(
        note = "Use connected_realms().get() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_connected_realm(
        &self,
        id: u32,
    ) -> Result<ConnectedRealm, BlizzardAPIClientError> {
        self.connected_realms().get(id).await
    }
}

#[cfg(test)]
mod tests;
