use crate::world_of_warcraft::{
    item::types::ItemSearchParameters,
    test_utils::{assert_success, create_test_client},
};

#[tokio::test]
#[ignore = "live Blizzard API, requires credentials"]
async fn test_item_functions() {
    let client = create_test_client();

    let item_search = client
        .items()
        .search(&ItemSearchParameters {
            _page: Some(1),
            locale: Some("en_US".to_string()),
            name: Some("Thunderfury".to_string()),
            orderby: Some("id".to_string()),
        })
        .await;
    assert_success(&item_search, "search_items");

    let item_search = item_search.unwrap();
    let item_id = item_search
        .results
        .first()
        .expect("expected search results")
        .data
        .id;
    let result = client.items().get(item_id).await;
    assert_success(&result, "get_item");

    let result = client.items().media(item_id).await;
    assert_success(&result, "get_item_media");
}
