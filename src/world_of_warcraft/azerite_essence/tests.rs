use crate::world_of_warcraft::{
    azerite_essence::types::AzeriteEssenceSearchParameters,
    test_utils::test_utils::{create_test_client, print_error},
};

#[tokio::test]
async fn test_azerite_essence_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Azerite Essence Functions ===");

    let azerite_essence_index = client.azerite_essences().index().await;
    print_error(&azerite_essence_index, "get_azerite_essence_index");

    let azerite_essence_id = azerite_essence_index
        .unwrap()
        .azerite_essences
        .first()
        .unwrap()
        .id;
    let azerite_essence = client.azerite_essences().get(azerite_essence_id).await;
    print_error(&azerite_essence, "get_azerite_essence");

    let azerite_essence_media_id = azerite_essence.unwrap().media.id;
    let azerite_essence_media = client
        .azerite_essences()
        .media(azerite_essence_media_id)
        .await;
    print_error(&azerite_essence_media, "get_azerite_essence_media");

    let search_params = AzeriteEssenceSearchParameters {
        _page: Some(1),
        orderby: Some("name".to_string()),
        allowed_specializations_id: Some(65),
    };
    let search_result = client.azerite_essences().search(&search_params).await;
    print_error(&search_result, "search_azerite_essences");
}
