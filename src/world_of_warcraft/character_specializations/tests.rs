use crate::world_of_warcraft::test_utils::{assert_success, create_test_client};

#[tokio::test]
#[ignore = "live Blizzard API, requires credentials"]
async fn test_character_specializations_functions() {
    let client = create_test_client();

    let result = client
        .character_specializations()
        .summary("zuljin", "panchäm")
        .await;
    assert_success(&result, "get_character_specializations_summary");
}
