use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

#[tokio::test]
async fn test_character_pvp_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Character PVP Functions ===");

    let result = client.get_character_pvp_summary("zuljin", "panchäm").await;
    print_error(&result, "get_character_pvp_summary");

    let result = client
        .get_character_pvp_bracket_statistics("zuljin", "panchäm", "2v2")
        .await;
    print_error(&result, "get_character_pvp_bracket_statistics");
}
