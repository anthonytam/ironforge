use super::{ConditionalResponse, Validators, fixtures::setup};
use crate::{Error, types::Href};
use serde_json::{Value, json};
use wiremock::{
    Mock, ResponseTemplate,
    matchers::{header, method, path, query_param},
};

const DATE: &str = "Wed, 21 Oct 2015 07:28:00 GMT";
const TAG: &str = r#"W/"version-1""#;

#[tokio::test]
async fn href_round_trips_validators_and_skips_decoding_on_304() {
    let (server, client) = setup(1).await;
    let href = Href {
        href: format!("{}/data?namespace=dynamic-us", server.uri()),
    };
    Mock::given(method("GET"))
        .and(path("/data"))
        .and(query_param("locale", "en_US"))
        .and(query_param("namespace", "dynamic-us"))
        .and(|request: &wiremock::Request| {
            !request.headers.contains_key("if-none-match")
                && !request.headers.contains_key("if-modified-since")
        })
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("Last-Modified", DATE)
                .insert_header("ETag", TAG)
                .set_body_json(json!({"id":9})),
        )
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/data"))
        .and(header("If-None-Match", TAG))
        // Compare the whole date because the list matcher splits on commas.
        .and(|r: &wiremock::Request| {
            r.headers
                .get("If-Modified-Since")
                .is_some_and(|v| v == DATE)
        })
        .respond_with(ResponseTemplate::new(304))
        .expect(1)
        .mount(&server)
        .await;
    let ConditionalResponse::Modified(response) = client
        .get_href_if_modified::<Value>(href.clone(), &Validators::default())
        .await
        .unwrap()
    else {
        panic!("expected initial data")
    };
    assert_eq!(response.data["id"], 9);
    assert_eq!(
        response.last_modified(),
        Some(httpdate::parse_http_date(DATE).unwrap())
    );
    assert_eq!(response.etag(), Some(TAG));
    let saved = serde_json::to_string(&response.validators()).unwrap();
    let restored = serde_json::from_str(&saved).unwrap();
    assert!(matches!(
        client
            .get_href_if_modified::<Value>(href, &restored)
            .await
            .unwrap(),
        ConditionalResponse::NotModified
    ));
}

#[tokio::test]
async fn rejects_invalid_validators_and_foreign_links_before_authentication() {
    let (server, client) = setup(0).await;
    let href = Href { href: server.uri() };
    for validators in [
        Validators {
            last_modified: Some("bad date".into()),
            etag: None,
        },
        Validators {
            last_modified: None,
            etag: Some("*".into()),
        },
        Validators {
            last_modified: None,
            etag: Some("\"tag\"\r\nX-Extra: x".into()),
        },
    ] {
        assert!(matches!(
            client
                .get_href_if_modified::<Value>(href.clone(), &validators)
                .await,
            Err(Error::ConfigurationError(_))
        ));
    }
    let external = Href {
        href: "https://example.invalid/data".into(),
    };
    assert!(matches!(
        client
            .get_href_if_modified::<Value>(external, &Validators::default())
            .await,
        Err(Error::InvalidResponseError(_))
    ));
}

#[tokio::test]
async fn unexpected_304_is_an_error_without_conditions() {
    let (server, client) = setup(1).await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(304))
        .expect(2)
        .mount(&server)
        .await;
    let href = Href { href: server.uri() };
    let error = client
        .get_href_if_modified::<Value>(href.clone(), &Validators::default())
        .await
        .unwrap_err();
    assert_eq!(error.http().unwrap().status, 304);
    let error = client
        .get_href_with_metadata::<Value>(href)
        .await
        .unwrap_err();
    assert_eq!(error.http().unwrap().status, 304);
}

#[cfg(any(
    feature = "wow-retail",
    feature = "wow-classic",
    feature = "wow-forever"
))]
#[tokio::test]
async fn auction_methods_preserve_routes_and_scopes() {
    let (server, client) = setup(1).await;
    let validators = Validators {
        etag: Some(TAG.into()),
        last_modified: None,
    };
    macro_rules! unchanged {
        ($request:expr,$ns:literal,$path:literal) => {{
            Mock::given(method("GET"))
                .and(path($path))
                .and(header("Authorization", "Bearer fixture-token"))
                .and(header("Battlenet-Namespace", $ns))
                .and(query_param("locale", "en_US"))
                .and(header("If-None-Match", TAG))
                .respond_with(ResponseTemplate::new(304))
                .expect(1)
                .mount(&server)
                .await;
            assert!(matches!(
                $request.await.unwrap(),
                ConditionalResponse::NotModified
            ));
        }};
    }
    #[cfg(feature = "wow-retail")]
    {
        let wow = client.world_of_warcraft();
        let ah = wow.auction_house();
        unchanged!(
            ah.auctions_if_modified(42, &validators),
            "dynamic-us",
            "/data/wow/connected-realm/42/auctions"
        );
        unchanged!(
            ah.commodities_if_modified(&validators),
            "dynamic-us",
            "/data/wow/auctions/commodities"
        );
    }
    #[cfg(feature = "wow-classic")]
    {
        let wow = client.world_of_warcraft_classic();
        let ah = wow.auction_house();
        unchanged!(
            ah.index_if_modified(42, &validators),
            "dynamic-classic-us",
            "/data/wow/connected-realm/42/auctions/index"
        );
        unchanged!(
            ah.auctions_if_modified(42, 2, &validators),
            "dynamic-classic-us",
            "/data/wow/connected-realm/42/auctions/2"
        );
        let era = client.world_of_warcraft_classic_era();
        unchanged!(
            era.auction_house().auctions_if_modified(42, 2, &validators),
            "dynamic-classic1x-us",
            "/data/wow/connected-realm/42/auctions/2"
        );
        unchanged!(
            era.auction_house().index_if_modified(42, &validators),
            "dynamic-classic1x-us",
            "/data/wow/connected-realm/42/auctions/index"
        );
    }
    #[cfg(feature = "wow-forever")]
    {
        let wow = client.world_of_warcraft_forever();
        let ah = wow.auction_house();
        unchanged!(
            ah.index_if_modified(3, &validators),
            "dynamic-forever-us",
            "/data/wow/ruleset/3/auctions/index"
        );
        unchanged!(
            ah.auctions_if_modified(3, 110, &validators),
            "dynamic-forever-us",
            "/data/wow/ruleset/3/auctions/110"
        );
        unchanged!(
            ah.commodities_if_modified(3, 110, &validators),
            "dynamic-forever-us",
            "/data/wow/ruleset/3/auctions/110/commodities"
        );
    }
}

#[tokio::test]
async fn retries_and_token_refresh_keep_the_original_conditions() {
    let (server, mut client) = setup(2).await;
    client.retry_policy = crate::RetryPolicy::exponential().max_delay(std::time::Duration::ZERO);
    for status in [503, 401, 304] {
        Mock::given(method("GET"))
            .and(header("If-None-Match", TAG))
            .respond_with(ResponseTemplate::new(status))
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
    }
    let validators = Validators {
        etag: Some(TAG.into()),
        last_modified: None,
    };
    let result = client
        .get_href_if_modified::<Value>(Href { href: server.uri() }, &validators)
        .await
        .unwrap();
    assert!(matches!(result, ConditionalResponse::NotModified));
}

#[tokio::test]
async fn modified_response_replaces_stale_validators_and_preserves_http_errors() {
    let (server, client) = setup(1).await;
    let href = Href { href: server.uri() };
    let previous = Validators {
        etag: Some(TAG.into()),
        last_modified: None,
    };
    for response in [
        ResponseTemplate::new(200)
            .insert_header("Last-Modified", DATE)
            .insert_header("ETag", "invalid")
            .set_body_json(json!({"id":2})),
        ResponseTemplate::new(404),
        ResponseTemplate::new(429).insert_header("Retry-After", "12"),
        ResponseTemplate::new(200).set_body_string("invalid JSON"),
    ] {
        Mock::given(method("GET"))
            .and(header("If-None-Match", TAG))
            .respond_with(response)
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
    }
    let poll = || client.get_href_if_modified::<Value>(href.clone(), &previous);
    let ConditionalResponse::Modified(response) = poll().await.unwrap() else {
        panic!("missing update")
    };
    assert_eq!(response.data["id"], 2);
    assert_eq!(
        response.validators(),
        Validators {
            last_modified: Some(DATE.into()),
            etag: None
        }
    );
    assert!(matches!(poll().await, Err(Error::EndpointNotFoundError(_))));
    let error = poll().await.unwrap_err();
    assert_eq!(
        error.http().unwrap().retry_after,
        Some(std::time::Duration::from_secs(12))
    );
    assert!(matches!(poll().await, Err(Error::DeserializationError(_))));
}

#[cfg(feature = "wow-retail")]
#[tokio::test]
async fn retail_snapshot_and_validators_come_from_one_get() {
    let (server, client) = setup(1).await;
    for status in [200, 304] {
        let mut response = ResponseTemplate::new(status);
        if status == 200 {
            response = response.insert_header("Last-Modified", DATE).set_body_raw(
                include_str!("../../tests/fixtures/auctions.json"),
                "application/json",
            );
        }
        Mock::given(method("GET"))
            .and(path("/data/wow/connected-realm/42/auctions"))
            .and(move |r: &wiremock::Request| match status {
                200 => !r.headers.contains_key("If-Modified-Since"),
                _ => r
                    .headers
                    .get("If-Modified-Since")
                    .is_some_and(|v| v == DATE),
            })
            .respond_with(response)
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
    }
    let wow = client.world_of_warcraft();
    let api = wow.auction_house();
    let first = api.auctions_with_metadata(42).await.unwrap();
    assert!(!first.data.auctions.is_empty());
    assert_eq!(first.status, 200);
    assert!(matches!(
        api.auctions_if_modified(42, &first.validators())
            .await
            .unwrap(),
        ConditionalResponse::NotModified
    ));
}
