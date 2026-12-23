use crate::world_of_warcraft::{
    connected_realm::types::ConnectedRealm,
    test_utils::{assert_success, create_test_client},
};

#[tokio::test]
#[ignore = "live Blizzard API, requires credentials"]
async fn test_connected_realm_functions() {
    let client = create_test_client();

    let connected_realm_index = client.connected_realms().index().await;
    assert_success(&connected_realm_index, "get_connected_realms_index");

    let connected_realm_index = connected_realm_index.unwrap();
    let connected_realm = connected_realm_index.connected_realms.first().unwrap();
    let connected_realm_id = client
        .get_href_data::<ConnectedRealm>(connected_realm)
        .await
        .unwrap()
        .id;
    let result = client.connected_realms().get(connected_realm_id).await;

    assert_success(&result, "get_connected_realm");
}
