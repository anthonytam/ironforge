use super::{
    WorldOfWarcraftClient,
    types::connected_realm::{ConnectedRealm, ConnectedRealmsIndex},
};
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(ConnectedRealmApi, connected_realms);

impl ConnectedRealmApi<'_> {
    pub async fn index(
        &self,
    ) -> Result<ConnectedRealmsIndex, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize("/data/wow/connected-realm/index".to_string(), "dynamic")
            .await
    }

    pub async fn get(
        &self,
        id: u32,
    ) -> Result<ConnectedRealm, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(format!("/data/wow/connected-realm/{id}"), "dynamic")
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
mod connected_realm_tests {
    use crate::world_of_warcraft::{test_utils::test_utils::{create_test_client, print_error}, types::connected_realm::ConnectedRealm};

    #[tokio::test]
    async fn test_connected_realm_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Connected Realm Functions ===");
        
        let connected_realm_index = client.connected_realms().index().await;
        print_error(&connected_realm_index, "get_connected_realms_index");

        let connected_realm_index = connected_realm_index.unwrap();
        let connected_realm = connected_realm_index.connected_realms.first().unwrap();
        let connected_realm_id = client.get_href_data::<ConnectedRealm>(connected_realm).await.unwrap().id;
        let result = client.connected_realms().get(connected_realm_id).await;

        print_error(&result, "get_connected_realm");
    }
}