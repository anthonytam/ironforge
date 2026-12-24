//! Regression checks for retail discovery, search and profile routes.
use super::{get, retail::respond, setup};
use crate::SearchQuery;
use serde_json::{Value, json};
use wiremock::{
    ResponseTemplate,
    matchers::{header, query_param},
};

fn link() -> Value {
    json!({"href":"https://example.invalid/resource"})
}

fn page(data: Value) -> Value {
    json!({"page":1,"pageSize":1,"maxPageSize":100,"pageCount":1,
        "results":[{"key":link(),"data":data}]})
}

#[tokio::test]
async fn connected_realm_search_preserves_localized_members_and_nested_filters() {
    use crate::world_of_warcraft::connected_realm::types::ConnectedRealmSearchParameters;
    let (server, wow) = setup().await;
    let zone = "America/New_York";
    let name = json!({"en_US":"Example","fr_FR":"Exemple"});
    let member = json!({"name":name,"id":3,"timezone":zone,"locale":"en_US",
        "category":name,"slug":"example","is_tournament":false,"region":{"name":name,"id":1},
        "type":{"type":"NORMAL","name":name}});
    get("/data/wow/search/connected-realm")
        .and(header("Battlenet-Namespace", "dynamic-us"))
        .and(query_param("status.type", "UP"))
        .and(query_param("realms.timezone", zone))
        .respond_with(ResponseTemplate::new(200).set_body_json(page(json!({
            "id":2,"has_queue":false,"status":{"type":"UP","name":name},
            "population":{"type":"LOW","name":name},"realms":[member]
        }))))
        .expect(4)
        .mount(&server)
        .await;
    let api = wow.connected_realms();
    let params = ConnectedRealmSearchParameters {
        status_type: Some("UP".into()),
        realms_timezone: Some(zone.into()),
        ..Default::default()
    };
    let result = api.search(&params).await.unwrap();
    assert_eq!(result.results[0].data.realms[0].name["fr_FR"], "Exemple");
    let query = SearchQuery::new()
        .field("status.type", "UP")
        .field("realms.timezone", zone);
    let result = api.search_with(&query).await.unwrap();
    assert_eq!(result.results[0].key.href, link()["href"]);
    for mut pages in [api.search_pages(&params), api.search_pages_with(&query)] {
        assert_eq!(
            pages.next_page().await.unwrap().unwrap().results[0].data.id,
            2
        );
        assert!(pages.next_page().await.unwrap().is_none());
    }
}

fn reference(id: u32) -> Value {
    json!({"key":link(),"id":id,"name":"Example"})
}

#[tokio::test]
async fn appearance_search_and_indexes_lead_to_details() {
    use crate::world_of_warcraft::item_appearance::types::ItemAppearanceSearchParameters;
    let (server, wow) = setup().await;
    let api = wow.item_appearances();
    assert!(matches!(
        api.slot("../index").await,
        Err(crate::Error::ConfigurationError(_))
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
    let appearance = json!({"id":3,"key":link()});
    for (path, body) in [
        ("set/index", json!({"appearance_sets":[reference(2)]})),
        (
            "set/2",
            json!({"id":2,"set_name":"Example","appearances":[appearance]}),
        ),
        ("slot/index", json!({"slots":[{"key":link()}]})),
        ("slot/HEAD", json!({"appearances":[appearance]})),
        (
            "3",
            json!({"id":3,"slot":{"type":"HEAD","name":"Head"},"item_class":reference(1),
            "item_subclass":reference(4),"item_display_info_id":5,"items":[reference(6)],"media":appearance}),
        ),
    ] {
        respond(
            &server,
            &format!("/data/wow/item-appearance/{path}"),
            "static-us",
            body,
        )
        .await;
    }
    let index = api.set_index().await.unwrap();
    let set = api.set(index.appearance_sets[0].id).await.unwrap();
    assert_eq!(
        api.slot_index().await.unwrap().slots[0].key.href,
        link()["href"]
    );
    let slot = api.slot("HEAD").await.unwrap();
    assert_eq!(slot.appearances[0].id, set.appearances[0].id);
    let detail = api.get(slot.appearances[0].id).await.unwrap();
    assert_eq!(detail.items[0].id, 6);
    get("/data/wow/search/item-appearance")
        .and(header("Battlenet-Namespace", "static-us"))
        .and(query_param("slot.type", "HEAD"))
        .respond_with(ResponseTemplate::new(200).set_body_json(page(
            json!({"id":3,"item_display_info_id":5,"slot":{"type":"HEAD","name":{"en_US":"Head"}}}),
        )))
        .expect(1)
        .mount(&server)
        .await;
    let params = ItemAppearanceSearchParameters {
        slot_type: Some("HEAD".into()),
        ..Default::default()
    };
    let result = api
        .search_pages(&params)
        .next_page()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(result.results[0].data.slot.name["en_US"], detail.slot.name);
}

#[tokio::test]
async fn housing_catalogs_use_static_routes_and_distinct_shapes() {
    let (server, wow) = setup().await;
    for (kind, key, detail) in [
        (
            "decor",
            "decor_items",
            json!({"id":3,"name":"Table","items":reference(5),
            "source":[{"recipes":[reference(7)]}]}),
        ),
        ("fixture", "fixtures", json!({"id":3,"name":"Roof"})),
        (
            "fixture-hook",
            "fixture_hooks",
            json!({"id":3,"type_name":"Roof","parent_fixture":reference(9)}),
        ),
        ("room", "rooms", json!({"id":3,"name":"Hall"})),
    ] {
        respond(
            &server,
            &format!("/data/wow/{kind}/index"),
            "static-us",
            json!({(key):[reference(3)]}),
        )
        .await;
        respond(&server, &format!("/data/wow/{kind}/3"), "static-us", detail).await;
    }
    assert_eq!(wow.decor().index().await.unwrap().decor_items[0].id, 3);
    let decor = wow.decor().get(3).await.unwrap();
    assert_eq!(decor.item.id, 5);
    assert_eq!(decor.sources[0].recipes[0].id, 7);
    assert_eq!(wow.fixtures().index().await.unwrap().fixtures[0].id, 3);
    assert!(wow.fixtures().get(3).await.unwrap().hooks.is_empty());
    assert_eq!(
        wow.fixture_hooks().index().await.unwrap().fixture_hooks[0].id,
        3
    );
    assert_eq!(
        wow.fixture_hooks().get(3).await.unwrap().parent_fixture.id,
        9
    );
    assert_eq!(wow.rooms().index().await.unwrap().rooms[0].id, 3);
    assert_eq!(wow.rooms().get(3).await.unwrap().name, "Hall");
}

#[tokio::test]
async fn housing_search_localizes_named_resources_and_accepts_id_only_hooks() {
    use crate::world_of_warcraft::housing::types::NamedHousingSearchParameters;
    let (server, wow) = setup().await;
    let named = json!({"id":3,"name":{"fr_FR":"Table"}});
    for kind in ["decor", "fixture", "room", "fixture-hook"] {
        let mut request = get(&format!("/data/wow/search/{kind}"))
            .and(header("Battlenet-Namespace", "static-us"));
        let mut data = named.clone();
        if kind == "fixture-hook" {
            data = json!({"id":3});
        } else {
            request = request.and(query_param("name.fr_FR", "Table"));
            if kind == "decor" {
                data["item"] = named.clone();
            }
        }
        request
            .respond_with(ResponseTemplate::new(200).set_body_json(page(data)))
            .expect(1)
            .mount(&server)
            .await;
    }
    let params = NamedHousingSearchParameters {
        name: Some("Table".into()),
        locale: Some("fr_FR".into()),
        ..Default::default()
    };
    assert_eq!(
        wow.decor().search(&params).await.unwrap().results[0]
            .data
            .item
            .id,
        3
    );
    assert_eq!(
        wow.rooms().search(&params).await.unwrap().results[0]
            .data
            .name["fr_FR"],
        "Table"
    );
    assert_eq!(
        wow.fixtures().search(&params).await.unwrap().results[0]
            .data
            .id,
        3
    );
    assert_eq!(
        wow.fixture_hooks()
            .search(&Default::default())
            .await
            .unwrap()
            .results[0]
            .data
            .id,
        3
    );
}

#[tokio::test]
async fn neighborhoods_are_scoped_to_dynamic_maps() {
    let (server, wow) = setup().await;
    respond(
        &server,
        "/data/wow/neighborhood-map/index",
        "dynamic-us",
        json!({"maps":[reference(2)]}),
    )
    .await;
    respond(
        &server,
        "/data/wow/neighborhood-map/2",
        "dynamic-us",
        json!({"id":2,"name":"Map"}),
    )
    .await;
    respond(
        &server,
        "/data/wow/neighborhood-map/2/neighborhood/42",
        "dynamic-us",
        json!({"id":42,"neighborhood_map":reference(2),"neighborhood_name":"Village"}),
    )
    .await;
    let api = wow.neighborhoods();
    let index = api.map_index().await.unwrap();
    let map = api.map(index.maps[0].id).await.unwrap();
    let village = api.get(map.id, 42).await.unwrap();
    assert_eq!(village.neighborhood_map.id, 2);
    assert_eq!(village.neighborhood_name, "Village");
}

#[tokio::test]
async fn character_housing_preserves_quantities_house_fields_and_missing_house_errors() {
    let (server, wow) = setup().await;
    let prefix = "/profile/wow/character/realm/hero";
    respond(
        &server,
        &format!("{prefix}/collections/decor"),
        "profile-us",
        json!({"decor_collected":[{"decor":reference(8),"quantity":3}]}),
    )
    .await;
    respond(
        &server,
        &format!("{prefix}/house/house-1"),
        "profile-us",
        json!({"example":{"nested":[1,2]}}),
    )
    .await;
    get(&format!("{prefix}/house/house-2"))
        .and(header("Battlenet-Namespace", "profile-us"))
        .respond_with(ResponseTemplate::new(404))
        .expect(1)
        .mount(&server)
        .await;

    let collection = wow
        .character_collections()
        .decor_collection_summary("realm", "hero")
        .await
        .unwrap();
    assert_eq!(collection.decor_collected[0].decor.id, 8);
    assert_eq!(collection.decor_collected[0].quantity, 3);
    let houses = wow.character_houses();
    let house = houses.summary("realm", "hero", 1).await.unwrap();
    assert_eq!(house.fields["example"]["nested"], json!([1, 2]));
    assert!(house.fields["_links"]["self"]["href"].is_string());
    assert!(matches!(
        houses.summary("realm", "hero", 2).await,
        Err(crate::Error::EndpointNotFoundError(_))
    ));
}
