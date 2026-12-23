use crate::world_of_warcraft::{
    test_utils::test_utils::{create_test_client, print_error},
    types::connected_realm::ConnectedRealm,
};

#[tokio::test]
async fn test_connected_realm_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Connected Realm Functions ===");

    let connected_realm_index = client.connected_realms().index().await;
    print_error(&connected_realm_index, "get_connected_realms_index");

    let connected_realm_index = connected_realm_index.unwrap();
    let connected_realm = connected_realm_index.connected_realms.first().unwrap();
    let connected_realm_id = client
        .get_href_data::<ConnectedRealm>(connected_realm)
        .await
        .unwrap()
        .id;
    let result = client.connected_realms().get(connected_realm_id).await;

    print_error(&result, "get_connected_realm");
}
