//! Offline request contracts. Each group has its own server and application cache.
//! Tests call the public resources. Expectations come from the retail catalog,
//! independently of the client's path construction and namespace selection.
use super::{Mock, MockServer, ResponseTemplate, header, method, path, setup_with_tokens};
use crate::{SearchQuery, UserToken};
use serde_json::{Value, json};
use std::{collections::BTreeSet, time::Duration};

fn user() -> UserToken {
    UserToken::new("fixture-user", "wow.profile", Duration::from_secs(600)).unwrap()
}

fn query() -> SearchQuery {
    SearchQuery::new().page(2).page_size(3)
}

async fn expect_request(server: &MockServer, route: &str, fixture: &Value) {
    let auth = if route.starts_with("/profile/user/") {
        "Bearer fixture-user"
    } else {
        "Bearer fixture-token"
    };
    let mut params = vec![("locale", "en_US")];
    let mut body = fixture["body"].clone();
    if route.starts_with("/data/wow/search/") {
        params.extend([("_page", "2"), ("_pageSize", "3")]);
        body = json!({"page":2,"pageSize":3,"maxPageSize":100,"pageCount":2,"results":[]});
    } else {
        body["_links"] = json!({"self":{"href":format!("https://example.invalid{route}")}});
    }
    params.sort_unstable();
    Mock::given(method("GET"))
        .and(path(route))
        .and(header("Authorization", auth))
        .and(header(
            "Battlenet-Namespace",
            fixture["namespace"].as_str().unwrap().to_owned(),
        ))
        .and(move |request: &wiremock::Request| {
            let mut actual: Vec<_> = request.url.query_pairs().collect();
            actual.sort_unstable();
            actual
                .iter()
                .map(|(k, v)| (k.as_ref(), v.as_ref()))
                .eq(params.iter().copied())
        })
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .expect(1)
        .mount(server)
        .await;
}

// Derive both the inventory and the tests from the same cases. A fixture
// without a call, an unregistered call or a duplicate route fails the suite.
macro_rules! contracts {
    ($file:literal, $count:literal, $( $group:ident($wow:ident) { $( $route:literal => $call:expr; )+ } )+) => {
        fn load_cases() -> serde_json::Map<String, Value> {
            serde_json::from_str(include_str!(concat!("../../../../tests/fixtures/", $file))).unwrap()
        }

        #[test]
        fn inventory() {
            let routes = [$($($route,)+)+];
            let unique = BTreeSet::from(routes);
            assert_eq!(unique.len(), routes.len(), "duplicate contract");
            let data = load_cases();
            assert_eq!(unique, data.keys().map(String::as_str).collect());
            assert_eq!(unique.len(), $count);
        }

        $(
            #[tokio::test]
            async fn $group() {
                let data = load_cases();
                let uses_app = [$($route,)+].iter().any(|p| !p.starts_with("/profile/user/"));
                let (server, $wow) = setup_with_tokens(u64::from(uses_app)).await;
                $(
                    expect_request(&server, $route, &data[$route]).await;
                    $call.await.unwrap_or_else(|e| panic!("{} failed: {e}", $route));
                )+
            }
        )+
    };
}

mod game_data;
mod profiles;
