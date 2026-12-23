use crate::world_of_warcraft::test_utils::{assert_success, create_test_client};

#[tokio::test]
#[ignore = "live Blizzard API, requires credentials"]
async fn test_guild_functions() {
    let client = create_test_client();

    let result = client.guilds().get("zuljin", "all-bread-no-meat").await;
    assert_success(&result, "get_guild");

    let result = client
        .guilds()
        .activity("zuljin", "all-bread-no-meat")
        .await;
    assert_success(&result, "get_guild_activity");

    let result = client
        .guilds()
        .achievements("zuljin", "all-bread-no-meat")
        .await;
    assert_success(&result, "get_guild_achievements");

    let result = client.guilds().roster("zuljin", "all-bread-no-meat").await;
    assert_success(&result, "get_guild_roster");
}
