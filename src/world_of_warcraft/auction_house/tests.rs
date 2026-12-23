use crate::world_of_warcraft::{
    connected_realm::types::ConnectedRealm,
    test_utils::test_utils::{create_test_client, print_error},
};

#[tokio::test]
async fn test_auction_house_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Auction House Functions ===");

    let connected_realm_index = client.connected_realms().index().await.unwrap();
    let connected_realm = connected_realm_index.connected_realms.first().unwrap();
    let connected_realm_id = client
        .get_href_data::<ConnectedRealm>(connected_realm)
        .await
        .unwrap()
        .id;
    let result = client.auction_house().auctions(connected_realm_id).await;
    print_error(&result, "get_auctions");

    let commodities_result = client.auction_house().commodities().await;
    print_error(&commodities_result, "get_commodity_auctions");
}
