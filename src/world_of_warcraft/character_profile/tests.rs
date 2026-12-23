use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

#[tokio::test]
async fn test_character_profile_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Character Profile Functions ===");

    let result = client
        .character_profile().summary("zuljin", "panchäm")
        .await;
    print_error(&result, "get_character_profile_summary");

    let result = client
        .character_profile().status("zuljin", "panchäm")
        .await;
    print_error(&result, "get_character_profile_status");
}
