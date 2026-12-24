//! Exercise the real transport without application credentials.
use super::fixtures::setup;
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{header, method, path, query_param},
};

fn request(endpoint: &str, namespace: &str) -> wiremock::MockBuilder {
    Mock::given(method("GET"))
        .and(path(endpoint))
        .and(header("Authorization", "Bearer fixture-token"))
        .and(header("Battlenet-Namespace", namespace))
        .and(query_param("locale", "en_US"))
}

async fn serve(server: &MockServer, namespace: &str, endpoint: &str, mut body: Value) {
    body["_links"] = json!({"self":{"href":"https://example.invalid/self"}});
    request(endpoint, namespace)
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .expect(1)
        .mount(server)
        .await;
}

#[cfg(feature = "wow-classic")]
#[tokio::test]
async fn classic_editions_select_their_own_namespace_and_share_oauth() {
    let (server, client) = setup(1).await;
    for (wow, ns) in [
        (client.world_of_warcraft_classic(), "dynamic-classic-us"),
        (
            client.world_of_warcraft_classic_era(),
            "dynamic-classic1x-us",
        ),
    ] {
        let link = json!({"href":"https://example.invalid/ref"});
        let kind = json!({"type":"UP","name":"Up"});
        serve(
            &server,
            ns,
            "/data/wow/connected-realm/index",
            json!({"connected_realms":[link]}),
        )
        .await;
        serve(
            &server,
            ns,
            "/data/wow/connected-realm/42",
            json!({"id":42,"has_queue":false,
            "status":kind,"population":kind,"realms":[],"auctions":link,"pvp_season":link}),
        )
        .await;
        serve(
            &server,
            ns,
            "/data/wow/connected-realm/42/auctions/index",
            json!({"auctions":[{"id":2,"name":"Example","key":link}]}),
        )
        .await;
        serve(&server,ns,"/data/wow/connected-realm/42/auctions/2",json!({"id":2,"name":"Example","connected_realm":link,
            "auctions":[{"id":7,"item":{"id":17,"rand":-3,"seed":4000000000_u64},"quantity":1,"bid":25,"time_left":"LONG"}]})).await;
        let realms = wow.connected_realms();
        assert_eq!(realms.index().await.unwrap().connected_realms.len(), 1);
        let realm = realms.get(42).await.unwrap();
        assert!(realm.pvp_season.is_some());
        let api = wow.auction_house();
        let index = api.index(realm.id).await.unwrap();
        let data = api.auctions(realm.id, index.auctions[0].id).await.unwrap();
        assert_eq!(data.auctions[0].item.rand, Some(-3));
        assert_eq!(data.auctions[0].item.seed, Some(4000000000));
        assert!(data.auctions[0].buyout.is_none());
    }
}

#[cfg(feature = "wow-forever")]
#[tokio::test]
async fn forever_uses_rulesets_and_house_scoped_commodities() {
    let (server, client) = setup(1).await;
    let wow = client.world_of_warcraft_forever();
    let ns = "dynamic-forever-us";
    let link = json!({"href":"https://example.invalid/ref"});
    serve(
        &server,
        ns,
        "/data/wow/ruleset/index",
        json!({"rulesets":[{"key":link,"id":3}]}),
    )
    .await;
    serve(
        &server,
        ns,
        "/data/wow/ruleset/3",
        json!({"id":3,"auctions":link,
        "status":{"type":"UP","name":"Up"}}),
    )
    .await;
    serve(
        &server,
        ns,
        "/data/wow/ruleset/3/auctions/index",
        json!({"auctions":[
        {"id":110,"key":link,"name":"Example"},{"id":123,"key":link,"name":"Example"}]}),
    )
    .await;
    serve(
        &server,
        ns,
        "/data/wow/ruleset/3/auctions/123",
        json!({"id":123,"commodities":link,
        "ruleset":link,"auctions":[{"id":1,"item":{"id":3,"context":2,"bonus_lists":[4],
        "modifiers":[{"type":2,"value":5}]},"quantity":1,"bid":7,"time_left":"SHORT"}]}),
    )
    .await;
    serve(&server,ns,"/data/wow/ruleset/3/auctions/123/commodities",json!({"auctions":[
        {"id":8,"item":{"id":5},"quantity":10,"unit_price":5000000000_u64,"time_left":"VERY_LONG"}]})).await;
    let rulesets = wow.rulesets();
    let index = rulesets.index().await.unwrap();
    let ruleset = rulesets.get(index.rulesets[0].id).await.unwrap();
    assert_eq!(ruleset.status.type_value, "UP");
    let api = wow.auction_house();
    let houses = api.index(ruleset.id).await.unwrap();
    let id = houses.auctions[1].id;
    let snapshot = api.auctions(ruleset.id, id).await.unwrap();
    assert_eq!(snapshot.id, id);
    assert_eq!(
        snapshot.auctions[0].item.modifiers.as_ref().unwrap()[0].modifier_value,
        5
    );
    assert!(snapshot.auctions[0].buyout.is_none());
    let commodities = api.commodities(ruleset.id, id).await.unwrap();
    assert_eq!(commodities.auctions[0].unit_price, Some(5000000000));
}

#[cfg(feature = "wow-classic")]
#[tokio::test]
async fn a_missing_classic_market_is_not_an_empty_snapshot() {
    let (server, client) = setup(1).await;
    let ns = "dynamic-classic1x-us";
    for endpoint in [
        "/data/wow/connected-realm/42/auctions/index",
        "/data/wow/connected-realm/42/auctions/2",
    ] {
        request(endpoint, ns)
            .respond_with(ResponseTemplate::new(404))
            .expect(1)
            .mount(&server)
            .await;
    }
    serve(
        &server,
        ns,
        "/data/wow/connected-realm/42/auctions/7",
        json!({"id":7,
        "connected_realm":{"href":"https://example.invalid/realm"}}),
    )
    .await;
    let wow = client.world_of_warcraft_classic_era();
    let api = wow.auction_house();
    assert!(matches!(
        api.index(42).await,
        Err(crate::Error::EndpointNotFoundError(_))
    ));
    assert!(matches!(
        api.auctions(42, 2).await,
        Err(crate::Error::EndpointNotFoundError(_))
    ));
    assert!(api.auctions(42, 7).await.unwrap().auctions.is_empty());
}

#[cfg(feature = "wow-forever")]
#[tokio::test]
async fn forever_handles_empty_markets_and_rejects_malformed_listings() {
    let (server, client) = setup(1).await;
    let ns = "dynamic-forever-us";
    let link = json!({"href":"https://example.invalid/ref"});
    serve(
        &server,
        ns,
        "/data/wow/ruleset/1/auctions/5",
        json!({"id":5,"ruleset":link,"commodities":link}),
    )
    .await;
    serve(
        &server,
        ns,
        "/data/wow/ruleset/1/auctions/5/commodities",
        json!({}),
    )
    .await;
    serve(
        &server,
        ns,
        "/data/wow/ruleset/1/auctions/6/commodities",
        json!({"auctions":[{"id":42}]}),
    )
    .await;
    let wow = client.world_of_warcraft_forever();
    let api = wow.auction_house();
    assert!(api.auctions(1, 5).await.unwrap().auctions.is_empty());
    assert!(api.commodities(1, 5).await.unwrap().auctions.is_empty());
    assert!(matches!(
        api.commodities(1, 6).await,
        Err(crate::Error::DeserializationError(_))
    ));
}

#[cfg(all(
    feature = "wow-retail",
    feature = "wow-classic",
    feature = "wow-forever"
))]
#[tokio::test]
async fn editions_share_a_token_without_leaking_namespaces() {
    let (server, client) = setup(1).await;
    serve(
        &server,
        "dynamic-us",
        "/data/wow/connected-realm/index",
        json!({"connected_realms":[]}),
    )
    .await;
    serve(
        &server,
        "dynamic-classic-us",
        "/data/wow/connected-realm/index",
        json!({"connected_realms":[]}),
    )
    .await;
    serve(
        &server,
        "dynamic-forever-us",
        "/data/wow/ruleset/index",
        json!({"rulesets":[]}),
    )
    .await;
    let retail = client.world_of_warcraft();
    let classic = client.world_of_warcraft_classic();
    let forever = client.world_of_warcraft_forever();
    let (a, b, c) = (
        retail.connected_realms(),
        classic.connected_realms(),
        forever.rulesets(),
    );
    let (retail, classic, forever) = tokio::join!(a.index(), b.index(), c.index());
    retail.unwrap();
    classic.unwrap();
    forever.unwrap();
}
