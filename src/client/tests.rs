use super::{BlizzardAPIClient, BlizzardAPIClientError};
use crate::world_of_warcraft::{
    SearchQuery, WorldOfWarcraftClient, auction_house::types::AuctionTimeLeft,
};
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{header, method, path, query_param},
};

async fn setup() -> (MockServer, WorldOfWarcraftClient) {
    let server = MockServer::start().await;
    let mut client = BlizzardAPIClient::builder()
        .client_id("fixture")
        .client_secret("secret")
        .build()
        .unwrap();
    client.mock_origin = Some(server.uri().parse().unwrap());
    // Keep loopback traffic local even on machines with an HTTP proxy.
    client.reqwest_client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    Mock::given(method("POST"))
        .and(path("/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token": "fixture-token", "expires_in": 3600,
            "token_type": "bearer", "sub": "fixture"
        })))
        .expect(1)
        .mount(&server)
        .await;
    (server, WorldOfWarcraftClient::get(client))
}

fn get(endpoint: &str) -> wiremock::MockBuilder {
    Mock::given(method("GET"))
        .and(path(endpoint))
        .and(header("Authorization", "Bearer fixture-token"))
        .and(query_param("locale", "en_US"))
}

#[tokio::test]
async fn clones_share_oauth_and_decode_both_auction_formats() {
    let (server, wow) = setup().await;
    for (endpoint, fixture) in [
        (
            "/data/wow/connected-realm/42/auctions",
            include_str!("../../tests/fixtures/auctions.json"),
        ),
        (
            "/data/wow/auctions/commodities",
            include_str!("../../tests/fixtures/commodities.json"),
        ),
    ] {
        get(endpoint)
            .and(header("Battlenet-Namespace", "dynamic-us"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(fixture, "application/json"))
            .expect(1)
            .mount(&server)
            .await;
    }
    let other = wow.clone();
    let realm = wow.auction_house();
    let regional = other.auction_house();
    let (auctions, commodities) = tokio::join!(realm.auctions(42), regional.commodities());
    let auction = &auctions.unwrap().auctions[0];
    assert_eq!(auction.id, 4_294_967_297);
    assert_eq!(auction.buyout, None);
    assert_eq!(auction.time_left, AuctionTimeLeft::VERY_LONG);
    assert_eq!(auction.item.modifiers.as_ref().unwrap()[0].modifier_type, 9);
    let commodities = commodities.unwrap();
    assert!(commodities.connected_realm.is_none());
    assert_eq!(commodities.auctions[0].unit_price, Some(550));
}

#[tokio::test]
async fn search_encodes_each_field_and_value_once() {
    let (server, wow) = setup().await;
    get("/data/wow/search/item")
        .and(header("Battlenet-Namespace", "static-us"))
        .and(query_param("name.fr_FR", "Cœur & + #?"))
        .and(query_param("quality.type!", "POOR||COMMON"))
        .and(query_param("id", "[10,100)"))
        .and(query_param("orderby", "id:desc,name:asc"))
        .and(query_param("_page", "2"))
        .and(query_param("_pageSize", "50"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"results":[]})))
        .expect(1)
        .mount(&server)
        .await;
    let query = SearchQuery::new()
        .field("name.fr_FR", "Cœur & + #?")
        .exclude("quality.type", "POOR||COMMON")
        .field("id", "[10,100)")
        .order_by("id:desc,name:asc")
        .page(2)
        .page_size(50);
    let data: Value = wow.search("item", "static", &query).await.unwrap();
    assert_eq!(data["results"], json!([]));
}

#[tokio::test]
async fn rate_limit_and_schema_errors_remain_distinct() {
    let (server, wow) = setup().await;
    for (id, status) in [(1, 429), (2, 200)] {
        get(&format!("/data/wow/item/{id}"))
            .respond_with(ResponseTemplate::new(status).set_body_json(json!({})))
            .expect(1)
            .mount(&server)
            .await;
    }
    let err = wow.items().get(1).await.unwrap_err();
    assert!(matches!(err, BlizzardAPIClientError::RateLimitError(_)));
    assert!(err.is_retryable());
    let err = wow.items().get(2).await.unwrap_err();
    assert!(matches!(
        err,
        BlizzardAPIClientError::DeserializationError(_)
    ));
    assert!(!err.is_retryable());
}

#[tokio::test]
async fn untrusted_links_fail_before_authentication() {
    use crate::world_of_warcraft::types::common::Href;
    let client = BlizzardAPIClient::builder()
        .client_id("fake")
        .client_secret("fake")
        .build()
        .unwrap();
    for href in [
        "http://us.api.blizzard.com/data",
        "https://us.api.blizzard.com:444/data",
        "https://us.api.blizzard.com.example.invalid/",
        "https://us.api.blizzard.com@example.invalid/",
        "https://user@us.api.blizzard.com/",
        "https://eu.api.blizzard.com/",
        "/data",
    ] {
        assert!(matches!(
            client
                .send_request_to_href(Href { href: href.into() })
                .await,
            Err(BlizzardAPIClientError::InvalidResponseError(_))
        ));
    }
    assert!(client.token.lock().await.is_none());
}

#[tokio::test]
async fn authenticated_links_do_not_follow_redirects() {
    use crate::world_of_warcraft::types::common::Href;
    let (server, wow) = setup().await;
    get("/link")
        .respond_with(ResponseTemplate::new(302).insert_header("location", "/other"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path("/other"))
        .respond_with(ResponseTemplate::new(200))
        .expect(0)
        .mount(&server)
        .await;
    let href = Href {
        href: format!("{}/link", server.uri()),
    };
    assert!(matches!(
        wow.client.send_request_to_href(href).await,
        Err(BlizzardAPIClientError::HttpRequestError { status: 302, .. })
    ));
}

#[tokio::test]
async fn search_defaults_to_client_locale_and_allows_an_override() {
    use crate::{
        Namespace, locale::Locale, region::Region,
        world_of_warcraft::item::types::ItemSearchParameters,
    };
    assert_eq!("eu".parse::<Region>().unwrap(), Region::EU);
    assert_eq!(Region::EU.default_locale(), Locale::en_GB);
    assert_eq!(Namespace::Profile.for_region(Region::KR), "profile-kr");
    let (server, mut wow) = setup().await;
    wow.client.locale = "fr_FR".parse().unwrap();
    for (locale, key) in [
        (None, "name.fr_FR"),
        (Some("es_ES".to_owned()), "name.es_ES"),
    ] {
        Mock::given(path("/data/wow/search/item"))
            .and(query_param(key, "test"))
            .and(query_param("locale", "fr_FR"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "page":1,"page_size":100,"max_page_size":1000,"page_count":0,
                "result_count":0,"results":[]
            })))
            .expect(1)
            .mount(&server)
            .await;
        wow.items()
            .search(&ItemSearchParameters {
                locale,
                name: Some("test".into()),
                _page: None,
                orderby: None,
            })
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn conditional_auction_poll_preserves_etag_and_handles_empty_304() {
    use crate::client::ConditionalResponse;
    let (server, wow) = setup().await;
    let endpoint = "/data/wow/auctions/commodities";
    let modified = "Wed, 21 Oct 2015 07:28:00 GMT";
    let tag = r#"W/"snapshot""#;
    get(endpoint)
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("Last-Modified", modified)
                .insert_header("ETag", tag)
                .set_body_raw(
                    include_str!("../../tests/fixtures/commodities.json"),
                    "application/json",
                ),
        )
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    get(endpoint)
        // The generic wiremock header matcher splits values on commas.
        .and(move |request: &wiremock::Request| {
            request
                .headers
                .get("if-modified-since")
                .is_some_and(|v| v == modified)
        })
        .and(header("If-None-Match", tag))
        .respond_with(ResponseTemplate::new(304))
        .expect(1)
        .mount(&server)
        .await;
    let api = wow.auction_house();
    let first = api.commodities_with_metadata().await.unwrap();
    assert_eq!(first.data.auctions.len(), 1);
    assert!(matches!(
        api.commodities_if_modified(first.validators())
            .await
            .unwrap(),
        ConditionalResponse::NotModified
    ));
}
