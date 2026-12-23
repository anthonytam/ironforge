use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

#[tokio::test]
async fn test_character_collections_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Character Encounters Functions ===");

    let result = client
        .character_encounters().summary("zuljin", "panchäm")
        .await;
    print_error(&result, "get_character_encounters_summary");

    let result = client.character_encounters().dungeons("zuljin", "panchäm").await;
    print_error(&result, "get_character_dungeons");

    let result = client.character_encounters().raids("zuljin", "panchäm").await;
    print_error(&result, "get_character_raids");
}
