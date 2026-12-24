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
