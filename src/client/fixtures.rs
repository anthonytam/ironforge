use super::BlizzardAPIClient;
use serde_json::json;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

pub(super) async fn setup(count: u64) -> (MockServer, BlizzardAPIClient) {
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
    (server, client)
}
