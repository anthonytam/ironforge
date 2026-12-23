use crate::world_of_warcraft::test_utils::{assert_success, create_test_client};

#[tokio::test]
#[ignore = "live Blizzard API, requires credentials"]
async fn test_heirloom_functions() {
    let client = create_test_client();

    let heirloom_index = client.heirlooms().index().await;
    assert_success(&heirloom_index, "get_heirloom_index");

    let heirloom_index = heirloom_index.unwrap();
    let heirloom = heirloom_index.heirlooms.first().unwrap();
    let result = client.heirlooms().get(heirloom.id).await;
    assert_success(&result, "get_heirloom");
}
