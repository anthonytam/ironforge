use crate::world_of_warcraft::test_utils::{assert_success, create_test_client};

#[tokio::test]
#[ignore = "live Blizzard API, requires credentials"]
async fn test_character_quests_functions() {
    let client = create_test_client();

    let result = client.character_quests().get("zuljin", "panchäm").await;
    assert_success(&result, "get_character_quests");

    let result = client
        .character_quests()
        .completed_quests("zuljin", "panchäm")
        .await;
    assert_success(&result, "get_character_completed_quests");
}
