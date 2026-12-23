use crate::world_of_warcraft::test_utils::{assert_success, create_test_client};

#[tokio::test]
#[ignore = "live Blizzard API, requires credentials"]
async fn test_character_collections_functions() {
    let client = create_test_client();

    let result = client
        .character_encounters()
        .summary("zuljin", "panchäm")
        .await;
    assert_success(&result, "get_character_encounters_summary");

    let result = client
        .character_encounters()
        .dungeons("zuljin", "panchäm")
        .await;
    assert_success(&result, "get_character_dungeons");

    let result = client
        .character_encounters()
        .raids("zuljin", "panchäm")
        .await;
    assert_success(&result, "get_character_raids");
}
