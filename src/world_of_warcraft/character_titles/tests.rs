use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

#[tokio::test]
async fn test_character_titles_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Character Titles Functions ===");

    let result = client
        .get_character_titles_summary("zuljin", "panchäm")
        .await;
    print_error(&result, "get_character_titles_summary");
}
