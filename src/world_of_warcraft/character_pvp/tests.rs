use crate::world_of_warcraft::test_utils::{assert_success, create_test_client};

#[tokio::test]
#[ignore = "live Blizzard API, requires credentials"]
async fn test_character_pvp_functions() {
    let client = create_test_client();

    let result = client.character_pvp().summary("zuljin", "panchäm").await;
    assert_success(&result, "get_character_pvp_summary");

    let result = client
        .character_pvp()
        .bracket_statistics("zuljin", "panchäm", "2v2")
        .await;
    assert_success(&result, "get_character_pvp_bracket_statistics");
}
