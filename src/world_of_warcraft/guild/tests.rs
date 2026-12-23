use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

#[tokio::test]
async fn test_guild_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Guild Functions ===");

    let result = client.guilds().get("zuljin", "all-bread-no-meat").await;
    print_error(&result, "get_guild");

    let result = client
        .guilds().activity("zuljin", "all-bread-no-meat")
        .await;
    print_error(&result, "get_guild_activity");

    let result = client
        .guilds().achievements("zuljin", "all-bread-no-meat")
        .await;
    print_error(&result, "get_guild_achievements");

    let result = client.guilds().roster("zuljin", "all-bread-no-meat").await;
    print_error(&result, "get_guild_roster");
}
