pub mod types;

use super::WorldOfWarcraftClient;
use self::types::{ConnectedRealm, ConnectedRealmsIndex};
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(ConnectedRealmApi, connected_realms, {
    index() -> ConnectedRealmsIndex => get_connected_realms_index;
    get(id: u32) -> ConnectedRealm => get_connected_realm;
});

impl WorldOfWarcraftClient {
    pub async fn get_connected_realms_index(
        &self,
    ) -> Result<ConnectedRealmsIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/connected-realm/index".to_string(), "dynamic")
            .await
    }

    pub async fn get_connected_realm(
        &self,
        id: u32,
    ) -> Result<ConnectedRealm, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/connected-realm/{id}"), "dynamic")
            .await
    }
}

#[cfg(test)]
mod tests;
