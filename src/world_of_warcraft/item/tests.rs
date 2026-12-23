use crate::world_of_warcraft::{
    item::types::{ItemSearchParameters, ItemSearchResponseItem},
    test_utils::test_utils::{create_test_client, print_error},
};

#[tokio::test]
async fn test_item_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Item Functions ===");

    let item_search = client
        .items()
        .search(&ItemSearchParameters {
            _page: Some(1),
            locale: Some("en_US".to_string()),
            name: Some("Thunderfury".to_string()),
            orderby: Some("id".to_string()),
        })
        .await;
    print_error(&item_search, "search_items");

    let item_search = item_search.unwrap();
    let item_id = client
        .get_href_data::<ItemSearchResponseItem>(&item_search.results.first().unwrap().key)
        .await
        .unwrap()
        .data
        .id;
    let result = client.items().get(item_id).await;
    print_error(&result, "get_item");

    let result = client.items().media(item_id).await;
    print_error(&result, "get_item_media");
}
