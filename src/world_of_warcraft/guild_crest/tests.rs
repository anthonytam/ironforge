use crate::world_of_warcraft::test_utils::{assert_success, create_test_client};

#[tokio::test]
#[ignore = "live Blizzard API, requires credentials"]
async fn test_guild_crest_functions() {
    let client = create_test_client();

    let guild_crest_index = client.guild_crest().components_index().await;
    assert_success(&guild_crest_index, "get_guild_crest_components_index");

    let guild_crest_index = guild_crest_index.unwrap();
    let guild_crest_border = guild_crest_index.borders.first().unwrap();
    let result = client
        .guild_crest()
        .border_media(guild_crest_border.id)
        .await;
    assert_success(&result, "get_guild_crest_border_media");

    let guild_crest_emblem = guild_crest_index.emblems.first().unwrap();
    let result = client
        .guild_crest()
        .emblem_media(guild_crest_emblem.id)
        .await;
    assert_success(&result, "get_guild_crest_emblem_media");
}
