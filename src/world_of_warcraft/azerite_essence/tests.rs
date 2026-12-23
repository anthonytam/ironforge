use crate::world_of_warcraft::{
    azerite_essence::types::AzeriteEssenceSearchParameters,
    test_utils::{assert_success, create_test_client},
};

#[tokio::test]
#[ignore = "live Blizzard API, requires credentials"]
async fn test_azerite_essence_functions() {
    let client = create_test_client();

    let azerite_essence_index = client.azerite_essences().index().await;
    assert_success(&azerite_essence_index, "get_azerite_essence_index");

    let azerite_essence_id = azerite_essence_index
        .unwrap()
        .azerite_essences
        .first()
        .unwrap()
        .id;
    let azerite_essence = client.azerite_essences().get(azerite_essence_id).await;
    assert_success(&azerite_essence, "get_azerite_essence");

    let azerite_essence_media_id = azerite_essence.unwrap().media.id;
    let azerite_essence_media = client
        .azerite_essences()
        .media(azerite_essence_media_id)
        .await;
    assert_success(&azerite_essence_media, "get_azerite_essence_media");

    let search_params = AzeriteEssenceSearchParameters {
        _page: Some(1),
        orderby: Some("name".to_string()),
        allowed_specializations_id: Some(65),
    };
    let search_result = client.azerite_essences().search(&search_params).await;
    assert_success(&search_result, "search_azerite_essences");
}
