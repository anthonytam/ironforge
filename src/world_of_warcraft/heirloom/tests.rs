use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

#[tokio::test]
async fn test_heirloom_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Heirloom Functions ===");

    let heirloom_index = client.heirlooms().index().await;
    print_error(&heirloom_index, "get_heirloom_index");

    let heirloom_index = heirloom_index.unwrap();
    let heirloom = heirloom_index.heirlooms.first().unwrap();
    let result = client.heirlooms().get(heirloom.id).await;
    print_error(&result, "get_heirloom");
}
