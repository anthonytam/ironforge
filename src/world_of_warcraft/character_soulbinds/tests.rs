use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

#[tokio::test]
async fn test_character_soulbinds_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Character Soulbinds Functions ===");

    let result = client.character_soulbinds().get("zuljin", "panchäm").await;
    print_error(&result, "get_character_soulbinds");
}
