use crate::world_of_warcraft::test_utils::{assert_success, create_test_client};

#[tokio::test]
#[ignore = "live Blizzard API, requires credentials"]
async fn test_character_mythic_keystone_profile_functions() {
    let client = create_test_client();

    let keystone_index = client
        .character_mythic_keystone_profile()
        .index("zuljin", "panchäm")
        .await;
    assert_success(
        &keystone_index,
        "get_character_mythic_keystone_profile_index",
    );

    let season_id = keystone_index.unwrap().seasons.first().unwrap().id;
    let season_details = client
        .character_mythic_keystone_profile()
        .mythic_keystone_season_details("zuljin", "panchäm", season_id)
        .await;
    assert_success(
        &season_details,
        "get_character_mythic_keystone_season_details",
    );
}
