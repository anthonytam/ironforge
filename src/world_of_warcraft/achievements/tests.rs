use crate::world_of_warcraft::test_utils::{assert_success, create_test_client};

#[tokio::test]
#[ignore = "live Blizzard API, requires credentials"]
async fn test_achievement_functions() {
    let client = create_test_client();

    let index_result = client.achievements().index().await;
    assert_success(&index_result, "get_achievements_index");

    let achievement_id = index_result.unwrap().achievements.first().unwrap().id;
    let achievement_result = client.achievements().get(achievement_id).await;
    assert_success(&achievement_result, "get_achievement");

    let media_id = achievement_result.unwrap().media.id;
    let media_result = client.achievements().media(media_id).await;
    assert_success(&media_result, "get_achievement_media");

    let index_result = client.achievements().categories_index().await;
    assert_success(&index_result, "get_achievement_categories_index");

    let category_id = index_result.unwrap().categories.first().unwrap().id;
    let category_result = client.achievements().category(category_id).await;
    assert_success(&category_result, "get_achievement_category");
}
