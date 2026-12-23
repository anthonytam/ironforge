use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

#[tokio::test]
async fn test_guild_crest_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Guild Crest Functions ===");

    let guild_crest_index = client.get_guild_crest_components_index().await;
    print_error(&guild_crest_index, "get_guild_crest_components_index");

    let guild_crest_index = guild_crest_index.unwrap();
    let guild_crest_border = guild_crest_index.borders.first().unwrap();
    let result = client
        .get_guild_crest_border_media(guild_crest_border.id)
        .await;
    print_error(&result, "get_guild_crest_border_media");

    let guild_crest_emblem = guild_crest_index.emblems.first().unwrap();
    let result = client
        .get_guild_crest_emblem_media(guild_crest_emblem.id)
        .await;
    print_error(&result, "get_guild_crest_emblem_media");
}
