use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

#[tokio::test]
async fn test_guild_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Guild Functions ===");

    let result = client.get_guild("zuljin", "all-bread-no-meat").await;
    print_error(&result, "get_guild");

    let result = client
        .get_guild_activity("zuljin", "all-bread-no-meat")
        .await;
    print_error(&result, "get_guild_activity");

    let result = client
        .get_guild_achievements("zuljin", "all-bread-no-meat")
        .await;
    print_error(&result, "get_guild_achievements");

    let result = client.get_guild_roster("zuljin", "all-bread-no-meat").await;
    print_error(&result, "get_guild_roster");
}
