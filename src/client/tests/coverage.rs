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
