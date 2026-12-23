use crate::world_of_warcraft::{
    connected_realm::types::ConnectedRealm,
    test_utils::{assert_success, create_test_client},
};

#[tokio::test]
#[ignore = "live Blizzard API, requires credentials"]
async fn test_auction_house_functions() {
    let client = create_test_client();

    let connected_realm_index = client.connected_realms().index().await.unwrap();
    let connected_realm = connected_realm_index.connected_realms.first().unwrap();
    let connected_realm_id = client
        .get_href_data::<ConnectedRealm>(connected_realm)
        .await
        .unwrap()
        .id;
    let result = client.auction_house().auctions(connected_realm_id).await;
    assert_success(&result, "get_auctions");

    let commodities_result = client.auction_house().commodities().await;
    assert_success(&commodities_result, "get_commodity_auctions");
}
