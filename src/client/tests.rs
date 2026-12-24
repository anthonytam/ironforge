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
    setup_with_tokens(1).await
}

async fn setup_with_tokens(count: u64) -> (MockServer, WorldOfWarcraftClient) {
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
        .expect(count)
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
        .and(query_param("inventory_type.type", "HEAD||NECK"))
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
        .exclude_any("quality.type", ["POOR", "COMMON"])
        .any_of("inventory_type.type", ["HEAD", "NECK"])
        .range("id", 10..100)
        .descending("id")
        .ascending("name")
        .page(2)
        .page_size(50);
    let data: Value = wow.search("item", "static", &query).await.unwrap();
    assert_eq!(data["results"], json!([]));
}

#[tokio::test]
async fn empty_search_lists_fail_before_authentication() {
    let (server, wow) = setup_with_tokens(0).await;
    let query = SearchQuery::new().any_of("id", Vec::<u32>::new());
    assert!(matches!(
        wow.items().search_with(&query).await,
        Err(BlizzardAPIClientError::ConfigurationError(_))
    ));
    let query = SearchQuery::new().exclude_any("id", Vec::<u32>::new());
    let mut pages = wow.items().search_pages_with(&query);
    assert!(matches!(
        pages.next_page().await,
        Err(BlizzardAPIClientError::ConfigurationError(_))
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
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
                .get_href_with_metadata::<Value>(Href { href: href.into() })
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
        wow.client.get_href_with_metadata::<Value>(href).await,
        Err(BlizzardAPIClientError::HttpRequestError(crate::HttpError {
            status: 302,
            ..
        }))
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
async fn retries_transient_statuses_but_only_refreshes_once() {
    let (server, mut wow) = setup_with_tokens(2).await;
    wow.client.retry_policy = super::RetryPolicy::exponential()
        .max_retries(5)
        .max_delay(std::time::Duration::ZERO);
    let endpoint = "/data/wow/item/5";
    for status in [503, 429, 401, 401] {
        get(endpoint)
            .respond_with(ResponseTemplate::new(status).insert_header("Retry-After", "0"))
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
    }
    assert!(matches!(
        wow.items().get(5).await,
        Err(BlizzardAPIClientError::AuthenticationError(_))
    ));
}

#[tokio::test]
async fn retry_budget_is_bounded_and_permanent_failures_are_final() {
    let (server, mut wow) = setup().await;
    wow.client.retry_policy = super::RetryPolicy::exponential()
        .max_retries(2)
        .initial_delay(std::time::Duration::ZERO);
    for (id, status, count) in [(1, 500, 3u64), (2, 403, 1), (3, 404, 1), (4, 200, 1)] {
        get(&format!("/data/wow/item/{id}"))
            .respond_with(ResponseTemplate::new(status))
            .expect(count)
            .mount(&server)
            .await;
        assert!(wow.items().get(id).await.is_err());
    }
}

#[tokio::test]
async fn typed_responses_preserve_metadata_when_following_links() {
    use crate::{ApiResponse, world_of_warcraft::types::common::Href};
    let (server, wow) = setup().await;
    get("/data/wow/connected-realm/index")
        .and(header("Battlenet-Namespace", "dynamic-us"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "_links": {"self": {"href": format!("{}/data/wow/connected-realm/index", server.uri())}},
            "connected_realms": [{"href": format!("{}/detail", server.uri())}]
        })))
        .expect(1)
        .mount(&server).await;
    get("/detail")
        .respond_with(
            ResponseTemplate::new(203)
                .insert_header("last-modified", "Wed, 21 Oct 2015 07:28:00 GMT")
                .set_body_json(json!({"href":format!("{}/next",server.uri())})),
        )
        .expect(1)
        .mount(&server)
        .await;
    get("/next")
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([42])))
        .expect(1)
        .mount(&server)
        .await;

    let index = wow.connected_realms().index().await.unwrap();
    let href = index.connected_realms.into_iter().next().unwrap();
    let detail: ApiResponse<Href> = wow.client.get_href_with_metadata(href).await.unwrap();
    assert_eq!(detail.status, 203);
    assert_eq!(
        detail.header("Last-Modified"),
        Some("Wed, 21 Oct 2015 07:28:00 GMT")
    );
    let next = wow
        .client
        .get_href_with_metadata::<Vec<u32>>(detail.data)
        .await
        .unwrap();
    assert_eq!(next.data, [42]);
    assert_eq!(next.header("last-modified"), None);
}

#[tokio::test]
async fn metadata_requests_preserve_http_and_json_errors() {
    use crate::world_of_warcraft::types::common::Href;
    let (server, wow) = setup().await;
    for (endpoint, status) in [("/missing", 404), ("/invalid", 200)] {
        get(endpoint)
            .respond_with(ResponseTemplate::new(status).set_body_string("invalid"))
            .expect(1)
            .mount(&server)
            .await;
    }
    assert!(matches!(
        wow.client
            .get_href_with_metadata::<Value>(Href {
                href: format!("{}/missing", server.uri())
            })
            .await,
        Err(BlizzardAPIClientError::EndpointNotFoundError(_))
    ));
    assert!(matches!(
        wow.client
            .get_href_with_metadata::<Value>(Href {
                href: format!("{}/invalid", server.uri())
            })
            .await,
        Err(BlizzardAPIClientError::DeserializationError(_))
    ));
}

fn assert_safe(err: &BlizzardAPIClientError) {
    for text in [format!("{err:?}"), err.to_string(), err.user_message()] {
        assert!(
            !text.contains("SENSITIVE"),
            "diagnostic leaked request or response data"
        );
    }
}

#[tokio::test]
async fn diagnostics_omit_credentials_even_after_authentication() {
    let (server, wow) = setup().await;
    wow.client.access_token().await.unwrap();
    let debug = format!("{:#?}", wow.client.clone());
    assert!(debug.contains("region"));
    assert!(!debug.contains("fixture"));
    assert!(!debug.contains("secret"));

    get("/error")
        .respond_with(ResponseTemplate::new(400).set_body_string("SENSITIVE_BODY"))
        .mount(&server)
        .await;
    get("/ok")
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-test", "SENSITIVE_HEADER")
                .set_body_json(json!("SENSITIVE_DATA")),
        )
        .mount(&server)
        .await;
    let link = |path: &str| crate::world_of_warcraft::types::common::Href {
        href: format!("{}/{path}?access_token=SENSITIVE_QUERY", server.uri()),
    };
    assert_safe(
        &wow.get_href_data::<Value>(&link("error"))
            .await
            .unwrap_err(),
    );
    assert_safe(&wow.get_href_data::<u64>(&link("ok")).await.unwrap_err());
    let response = wow
        .client
        .get_href_with_metadata::<String>(link("ok"))
        .await
        .unwrap();
    assert_eq!(response.header("x-test"), Some("SENSITIVE_HEADER"));
    assert!(!format!("{response:?}").contains("SENSITIVE"));
}

#[tokio::test]
async fn oauth_errors_do_not_echo_response_bodies() {
    let (server, wow) = setup_with_tokens(0).await;
    server.reset().await;
    Mock::given(path("/token"))
        .respond_with(ResponseTemplate::new(401).set_body_string("SENSITIVE_OAUTH"))
        .expect(1)
        .mount(&server)
        .await;
    let err = wow.client.access_token().await.unwrap_err();
    assert_safe(&err);
    assert_eq!(err.http().unwrap().endpoint, crate::Endpoint::OAuth);
    assert_eq!(err.http().unwrap().status, 401);
    assert!(!err.is_retryable());
}

#[tokio::test]
async fn final_http_failure_retains_status_endpoint_and_server_delay() {
    use crate::Endpoint;
    let (server, mut wow) = setup().await;
    wow.client.retry_policy = super::RetryPolicy::exponential();
    get("/data/wow/item/10")
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "90"))
        .expect(1)
        .mount(&server)
        .await;
    let err = wow.items().get(10).await.unwrap_err();
    let http = err.http().unwrap();
    assert_eq!(http.status, 429);
    assert_eq!(http.endpoint, Endpoint::Api("/data/wow/item/10".into()));
    assert_eq!(http.retry_after, Some(std::time::Duration::from_secs(90)));
    assert!(err.is_retryable());

    get("/SENSITIVE_PATH")
        .respond_with(ResponseTemplate::new(503).insert_header("Retry-After", "invalid"))
        .expect(1)
        .mount(&server)
        .await;
    wow.client.retry_policy = Default::default();
    let href = crate::world_of_warcraft::types::common::Href {
        href: format!("{}/SENSITIVE_PATH?auth=SENSITIVE_QUERY", server.uri()),
    };
    let err = wow.get_href_data::<Value>(&href).await.unwrap_err();
    let http = err.http().unwrap();
    assert_eq!(http.status, 503);
    assert_eq!(http.endpoint, Endpoint::Link("/SENSITIVE_PATH".into()));
    assert_eq!(http.retry_after, None);
    assert_safe(&err);
}

#[tokio::test]
async fn transport_errors_keep_a_source_without_query_strings() {
    use std::error::Error;
    let request = reqwest::Client::new()
        .get("http://127.0.0.1:1/?token=SENSITIVE")
        .header("invalid", "\n")
        .send()
        .await;
    let err = super::request::checked(request, crate::Endpoint::Link("/".into())).unwrap_err();
    assert!(err.http().is_none());
    assert_safe(&err);
    let cause = err.source().unwrap().source().unwrap();
    assert!(!format!("{cause:?}").contains("SENSITIVE"));
}

#[tokio::test]
async fn typed_searches_preserve_filters_order_and_namespace() {
    use crate::world_of_warcraft::{
        azerite_essence::types::AzeriteEssenceSearchParameters,
        creature::types::CreatureSearchParameters, item::types::ItemSearchParameters,
        journal::types::JournalEncounterSearchParameters,
        media_search::types::MediaSearchParameters, mount::types::MountSearchParameters,
        realm::types::RealmSearchParameters, spell::types::SpellSearchParameters,
    };
    let (server, wow) = setup().await;
    macro_rules! check {
        ($api:ident, $method:ident, $pages:ident, $custom:ident, $custom_pages:ident, $doc:literal, $ns:literal, $key:literal, $value:literal, $params:ident { $($fields:tt)* }) => {{
            get(concat!("/data/wow/search/", $doc))
                .and(header("Battlenet-Namespace", $ns))
                .and(query_param("_page", "2"))
                .and(query_param("orderby", "id:desc"))
                .and(query_param($key, $value))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "page":2, "pageSize":0, "maxPageSize":100, "pageCount":1, "results":[]
                })))
                .expect(4)
                .mount(&server).await;
            let params = $params { _page: Some(2), orderby: Some("id:desc".into()), $($fields)* };
            wow.$api().$method(&params).await.unwrap();
            let mut pages = { let owned = params; wow.$api().$pages(&owned) };
            assert!(pages.next_page().await.unwrap().is_none());
            assert!(pages.is_finished());

            let query = SearchQuery::new().field($key, $value).order_by("id:desc").page(2);
            let response = wow.$api().$custom(&query).await.unwrap();
            assert_eq!(response.page, 2);
            let mut custom = wow.$api().$custom_pages(&query);
            assert!(custom.next_page().await.unwrap().is_none());
            let _: $params = Default::default();
        }};
    }
    check!(
        items,
        search,
        search_pages,
        search_with,
        search_pages_with,
        "item",
        "static-us",
        "name.fr_FR",
        "A & B",
        ItemSearchParameters {
            name: Some("A & B".into()),
            locale: Some("fr_FR".into())
        }
    );
    check!(
        creatures,
        search,
        search_pages,
        search_with,
        search_pages_with,
        "creature",
        "static-us",
        "name.en_US",
        "fox",
        CreatureSearchParameters {
            name: Some("fox".into()),
            locale: None
        }
    );
    check!(
        mounts,
        search,
        search_pages,
        search_with,
        search_pages_with,
        "mount",
        "static-us",
        "name.en_US",
        "cat",
        MountSearchParameters {
            name: Some("cat".into()),
            locale: None
        }
    );
    check!(
        spells,
        search,
        search_pages,
        search_with,
        search_pages_with,
        "spell",
        "static-us",
        "name.en_US",
        "fire",
        SpellSearchParameters {
            name: Some("fire".into()),
            locale: None
        }
    );
    check!(
        realms,
        search,
        search_pages,
        search_with,
        search_pages_with,
        "realm",
        "dynamic-us",
        "timezone",
        "America/New_York",
        RealmSearchParameters {
            timezone: Some("America/New_York".into())
        }
    );
    check!(
        media,
        search,
        search_pages,
        search_with,
        search_pages_with,
        "media",
        "static-us",
        "tags",
        "item",
        MediaSearchParameters {
            tags: Some("item".into())
        }
    );
    check!(
        azerite_essences,
        search,
        search_pages,
        search_with,
        search_pages_with,
        "azerite-essence",
        "static-us",
        "allowed_specializations.id",
        "65",
        AzeriteEssenceSearchParameters {
            allowed_specializations_id: Some(65)
        }
    );
    check!(
        journal,
        encounter_search,
        encounter_search_pages,
        encounter_search_with,
        encounter_search_pages_with,
        "journal-encounter",
        "static-us",
        "instance.name.de_DE",
        "Turm",
        JournalEncounterSearchParameters {
            instance_name: Some("Turm".into()),
            locale: Some("de_DE".into())
        }
    );
}

mod contracts;
mod coverage;
mod oauth;
mod pagination;
mod retail;
