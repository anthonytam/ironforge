//! Retail request paths and synthetic response shapes.
use super::{get, setup};
use serde_json::{Value, json};
use wiremock::{MockServer, ResponseTemplate, matchers::header};

pub(super) async fn respond(server: &MockServer, path: &str, namespace: &str, mut body: Value) {
    body["_links"] = json!({"self":{"href":format!("https://example.invalid{path}")}});
    get(path)
        .and(header("Battlenet-Namespace", namespace))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .expect(1)
        .mount(server)
        .await;
}

#[tokio::test]
async fn quest_indexes_link_to_categories_areas_and_types() {
    let (server, wow) = setup().await;
    let link = json!({"href":"https://example.invalid/index"});
    let entry = json!({"key":link,"name":"Example","id":7});
    respond(
        &server,
        "/data/wow/quest/index",
        "static-us",
        json!({"categories":link,"areas":link,"types":link}),
    )
    .await;
    for (resource, field) in [
        ("category", "categories"),
        ("area", "areas"),
        ("type", "types"),
    ] {
        respond(
            &server,
            &format!("/data/wow/quest/{resource}/index"),
            "static-us",
            json!({(field):[entry]}),
        )
        .await;
        respond(
            &server,
            &format!("/data/wow/quest/{resource}/7"),
            "static-us",
            json!({"id":7,(resource):"Example","quests":[entry]}),
        )
        .await;
    }
    let quests = wow.quests();
    assert_eq!(quests.index().await.unwrap().areas.href, link["href"]);
    assert_eq!(quests.area_index().await.unwrap().areas[0].id, 7);
    assert_eq!(quests.category_index().await.unwrap().categories[0].id, 7);
    assert_eq!(quests.type_index().await.unwrap().types[0].id, 7);
    assert_eq!(quests.area(7).await.unwrap().quests[0].id, 7);
    assert_eq!(quests.category(7).await.unwrap().quests[0].id, 7);
    assert_eq!(quests.quest_type(7).await.unwrap().quests[0].id, 7);
}

#[tokio::test]
async fn quests_distinguish_guaranteed_items_from_choices() {
    let (server, wow) = setup().await;
    let entry = json!({"key":{"href":"https://example.invalid"},"id":2,"name":"Example"});
    respond(&server,"/data/wow/quest/4","static-us",json!({
        "id":4,"title":"Example","description":"Example","category":entry,"requirements":{},
        "rewards":{
            "money":{"value":10501,"units":{"gold":1,"silver":5,"copper":1}},
            "items":{"items":[{"item":entry,"quantity":2}],
                "choice_of":[{"item":entry,"requirements":{"playable_specializations":[entry]}}]}
        }
    })).await;
    let quest = wow.quests().get(4).await.unwrap();
    assert!(quest.area.is_none());
    let rewards = quest.rewards.unwrap();
    let money = rewards.money.unwrap();
    assert_eq!((money.value, money.units.silver), (10501, 5));
    let items = rewards.items.unwrap();
    assert_eq!(items.items[0].quantity, Some(2));
    assert_eq!(items.choice_of[0].quantity, None);
    assert_eq!(
        items.choice_of[0]
            .requirements
            .as_ref()
            .unwrap()
            .playable_specializations[0]
            .id,
        2
    );
}

#[tokio::test]
async fn keystone_resources_use_dynamic_data_and_accept_active_seasons() {
    let (server, wow) = setup().await;
    let link = json!({"href":"https://example.invalid"});
    let entry = json!({"key":link,"id":1,"name":"Example"});
    for (suffix, body) in [
        ("index", json!({"dungeons":link,"seasons":link})),
        ("dungeon/index", json!({"dungeons":[entry]})),
        (
            "dungeon/1",
            json!({"id":1,"name":"Example","map":{"id":1,"name":"Example"},
            "zone":{"slug":"example"},"dungeon":entry,"keystone_upgrades":[],"is_tracked":false}),
        ),
        (
            "period/index",
            json!({"current_period":entry,"periods":[entry]}),
        ),
        (
            "period/1",
            json!({"id":1,"start_timestamp":1,"end_timestamp":2}),
        ),
        (
            "season/index",
            json!({"current_season":entry,"seasons":[entry]}),
        ),
        (
            "season/1",
            json!({"id":1,"start_timestamp":3,"periods":[entry]}),
        ),
        (
            "season/2",
            json!({"id":2,"start_timestamp":1,"end_timestamp":3,"periods":[]}),
        ),
    ] {
        respond(
            &server,
            &format!("/data/wow/mythic-keystone/{suffix}"),
            "dynamic-us",
            body,
        )
        .await;
    }
    let api = wow.mythic_keystone_dungeons();
    api.mythic_keystone_index().await.unwrap();
    let index = api.index().await.unwrap();
    let dungeon = api.get(index.dungeons[0].id).await.unwrap();
    assert_eq!(dungeon.zone.slug, "example");
    assert!(dungeon.media.is_none());
    let periods = api.mythic_keystone_period_index().await.unwrap();
    let period = api
        .mythic_keystone_period(periods.current_period.id)
        .await
        .unwrap();
    assert_eq!(period.end_timestamp, 2);
    let seasons = api.mythic_keystone_season_index().await.unwrap();
    let active = api
        .mythic_keystone_season(seasons.current_season.id)
        .await
        .unwrap();
    assert_eq!(active.end_timestamp, None);
    let past = api.mythic_keystone_season(2).await.unwrap();
    assert_eq!(past.end_timestamp, Some(3));
}

#[tokio::test]
async fn talent_routes_preserve_sparse_nodes_and_hero_choices() {
    let (server, wow) = setup().await;
    let key = json!({"href":"https://example.invalid"});
    let tree = json!({"key":key,"name":"Example"});
    let entry = json!({"key":key,"name":"Example","id":1});
    let node = json!({"id":3,"display_col":1,"display_row":2,"raw_position_x":1.5,
        "raw_position_y":2.5,"node_type":{"id":2,"type":"CHOICE"}});
    let mut hero_node = node.clone();
    hero_node["ranks"] = json!([{"rank":1,"choice_of_tooltips":[{
        "talent":entry,"spell_tooltip":{"spell":entry,"cast_time":"Instant","description":null}
    }]}]);
    respond(
        &server,
        "/data/wow/talent-tree/index",
        "static-us",
        json!({
            "class_talent_trees":[tree],"spec_talent_trees":[tree],"hero_talent_trees":[entry]
        }),
    )
    .await;
    respond(
        &server,
        "/data/wow/talent-tree/7",
        "static-us",
        json!({
            "id":7,"spec_talent_trees":[tree],"talent_nodes":[node]
        }),
    )
    .await;
    respond(&server,"/data/wow/talent-tree/7/playable-specialization/1","static-us",json!({
        "id":7,"name":"Example","media":{"key":key},"playable_class":entry,
        "playable_specialization":entry,"class_talent_nodes":[],"spec_talent_nodes":[node],
        "restriction_lines":[{"required_points":4,"restricted_row":1.5,"is_for_class":true}],
        "hero_talent_trees":[{"name":"Hero","id":1,"media":{"key":key,"id":1},
            "hero_talent_nodes":[hero_node],"playable_class":entry,"playable_specializations":[entry]}]
    })).await;
    let api = wow.talents();
    let index = api.tree_index().await.unwrap();
    assert_eq!(index.spec_talent_trees[0].id, None);
    assert_eq!(index.hero_talent_trees[0].id, 1);
    let nodes = api.tree_nodes(7).await.unwrap();
    assert!(nodes.talent_nodes[0].ranks.is_empty());
    let tree = api.tree(7, 1).await.unwrap();
    assert_eq!(tree.media.key.href, key["href"]);
    assert_eq!(tree.restriction_lines[0].restricted_row, 1.5);
    let rank = &tree.hero_talent_trees[0].hero_talent_nodes[0].ranks[0];
    let choice = &rank.choice_of_tooltips.as_ref().unwrap()[0];
    assert_eq!(choice.talent.id, 1);
    assert!(choice.spell_tooltip.description.is_none());
}

#[tokio::test]
async fn item_indexes_lead_to_classes_subclasses_and_sets() {
    let (server, wow) = setup().await;
    let class = json!({"id":2,"key":{"href":"https://example.invalid/class"},"name":"Weapons"});
    let subclass =
        json!({"id":7,"key":{"href":"https://example.invalid/subclass"},"name":"Swords"});
    let set = json!({"id":3,"key":{"href":"https://example.invalid/set"},"name":"Set"});
    for (suffix, body) in [
        ("item-class/index", json!({"item_classes":[class]})),
        (
            "item-class/2",
            json!({"id":2,"name":"Weapons","item_subclasses":[subclass]}),
        ),
        (
            "item-class/2/item-subclass/7",
            json!({"id":7,"item_class":class,"display_name":"Swords"}),
        ),
        ("item-set/index", json!({"item_sets":[set]})),
        (
            "item-set/3",
            json!({"id":3,"name":"Set","items":[],"effects":[]}),
        ),
    ] {
        respond(&server, &format!("/data/wow/{suffix}"), "static-us", body).await;
    }
    let items = wow.items();
    let classes = items.class_index().await.unwrap();
    let class = items.class(classes.item_classes[0].id).await.unwrap();
    let subclass = items
        .subclass(class.class_id, class.item_subclasses[0].id)
        .await
        .unwrap();
    assert_eq!((subclass.item_class.id, subclass.subclass_id), (2, 7));
    assert_eq!(subclass.hide_subclass_in_tooltips, None);
    let sets = items.set_index().await.unwrap();
    let set = items.set(sets.item_sets[0].id).await.unwrap();
    assert_eq!(set.id, 3);
    assert_eq!(set.is_effect_active, None);
}

#[tokio::test]
async fn media_endpoints_return_documents_instead_of_embedded_references() {
    let (server, wow) = setup().await;
    let asset = json!({"key":"icon","value":"https://example.invalid/icon"});
    for resource in [
        "creature-display",
        "azerite-essence",
        "guild-crest/border",
        "guild-crest/emblem",
    ] {
        respond(
            &server,
            &format!("/data/wow/media/{resource}/5"),
            "static-us",
            json!({"id":5,"assets":[asset]}),
        )
        .await;
    }
    let display = wow.creatures().display_media(5).await.unwrap();
    assert_eq!(display.assets[0].file_data_id, None);
    let essence = wow.azerite_essences().media(5).await.unwrap();
    assert_eq!(essence.assets[0].value, asset["value"]);
    let crest = wow.guild_crest();
    assert_eq!(crest.border_media(5).await.unwrap().assets[0].key, "icon");
    assert_eq!(crest.emblem_media(5).await.unwrap().assets[0].key, "icon");
}

#[tokio::test]
async fn character_transmogs_use_plural_path_and_slot_groups() {
    let (server, wow) = setup().await;
    let key = json!({"href":"https://example.invalid"});
    respond(
        &server,
        "/profile/wow/character/realm/example/collections/transmogs",
        "profile-us",
        json!({"appearance_sets":[{"key":key,"id":1,"name":"Example"}],
            "slots":[{"slot":{"type":"HEAD","name":"Head"},"appearances":[{"key":key,"id":2}]}]}),
    )
    .await;
    let result = wow
        .character_collections()
        .transmog_collection_summary("realm", "example")
        .await
        .unwrap();
    assert!(result.character.is_none());
    assert_eq!(result.appearance_sets[0].id, 1);
    assert_eq!(result.slots[0].appearances[0].id, 2);
}

// Both public views share one documented path. Count the route only once.
#[tokio::test]
async fn guild_crest_index_supports_both_views() {
    let (server, wow) = setup().await;
    let link = json!({"href":"https://example.invalid/crest"});
    let component = json!({"id":7,"media":{"id":42,"key":link}});
    let body = json!({
        "_links":{"self":link},
        "emblems":[component],
        "borders":[component],
        "colors":{"backgrounds":[],"borders":[],"emblems":[]}
    });
    get("/data/wow/guild-crest/index")
        .and(header("Battlenet-Namespace", "static-us"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .expect(2)
        .mount(&server)
        .await;
    let crest = wow.guild_crest();
    assert_eq!(crest.index().await.unwrap().emblems[0].media.id, 42);
    assert_eq!(crest.components_index().await.unwrap().borders[0].id, 7);
}
