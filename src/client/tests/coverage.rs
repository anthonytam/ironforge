//! Regression checks for retail discovery, search and profile routes.
use super::{get, setup};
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
