use crate::world_of_warcraft::{
    creature::types::{CreatureSearchParameters, CreatureSearchResponseItem},
    test_utils::test_utils::{create_test_client, print_error},
};

#[tokio::test]
async fn test_creature_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Creature Functions ===");

    let creature_search_params = CreatureSearchParameters {
        _page: Some(1),
        locale: Some("en_US".to_string()),
        name: Some("Dragon".to_string()),
        orderby: Some("id".to_string()),
    };
    let creature_search_response = client.creatures().search(&creature_search_params).await;
    print_error(&creature_search_response, "search_creatures");

    let creature_search_response = creature_search_response.unwrap();
    let creature_id = client
        .get_href_data::<CreatureSearchResponseItem>(
            &creature_search_response.results.first().unwrap().key,
        )
        .await
        .unwrap()
        .data
        .id;
    let creature = client.creatures().get(creature_id).await;
    print_error(&creature, "get_creature");

    let creature = creature.unwrap();
    let creature_display_media = client
        .creatures()
        .display_media(creature.creature_displays.first().unwrap().id)
        .await;
    print_error(&creature_display_media, "get_creature_display_media");

    let creature_family_index = client.creatures().family_index().await;
    print_error(&creature_family_index, "get_creature_family_index");

    let creature_family_index = creature_family_index.unwrap();
    let creature_family = creature_family_index.creature_families.first().unwrap();
    let creature_family = client.creatures().family(creature_family.id).await;
    print_error(&creature_family, "get_creature_family");

    let creature_family = creature_family.unwrap();
    let creature_family_media = client.creatures().family_media(creature_family.id).await;
    print_error(&creature_family_media, "get_creature_family_media");

    let creature_type_index = client.creatures().type_index().await;
    print_error(&creature_type_index, "get_creature_type_index");

    let creature_type_index = creature_type_index.unwrap();
    let creature_type = creature_type_index.creature_types.first().unwrap();
    let creature_type = client.creatures().creature_type(creature_type.id).await;
    print_error(&creature_type, "get_creature_type");
}
