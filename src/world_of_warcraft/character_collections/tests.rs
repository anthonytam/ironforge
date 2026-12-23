use crate::world_of_warcraft::test_utils::{assert_success, create_test_client};

#[tokio::test]
#[ignore = "live Blizzard API, requires credentials"]
async fn test_character_collections_functions() {
    let client = create_test_client();

    let result = client
        .character_collections()
        .index("zuljin", "panchäm")
        .await;
    assert_success(&result, "get_character_collections_index");

    let result = client
        .character_collections()
        .mounts_collection_summary("zuljin", "panchäm")
        .await;
    assert_success(&result, "get_character_mounts_collection_summary");

    let result = client
        .character_collections()
        .pets_collection_summary("zuljin", "panchäm")
        .await;
    assert_success(&result, "get_character_pets_collection_summary");

    let result = client
        .character_collections()
        .toys_collection_summary("zuljin", "panchäm")
        .await;
    assert_success(&result, "get_character_toys_collection_summary");

    let result = client
        .character_collections()
        .heirlooms_collection_summary("zuljin", "panchäm")
        .await;
    assert_success(&result, "get_character_heirlooms_collection_summary");

    let result = client
        .character_collections()
        .transmog_collection_summary("zuljin", "panchäm")
        .await;
    assert_success(&result, "get_character_transmog_collection_summary");
}
