//! Retail request paths and synthetic response shapes.
use super::{get, setup};
use serde_json::{Value, json};
use wiremock::{MockServer, ResponseTemplate, matchers::header};

async fn respond(server: &MockServer, path: &str, namespace: &str, mut body: Value) {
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
