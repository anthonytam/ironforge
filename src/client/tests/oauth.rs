use super::{Mock, ResponseTemplate, header, json, method, path, setup_with_tokens};
use crate::{Error, UserToken};
use std::time::Duration;

const CALLBACK: &str = "https://example.invalid/callback?a=1&b=2";

#[tokio::test]
async fn consent_binds_state_and_exchanges_code_once() {
    let (server, wow) = setup_with_tokens(0).await;
    server.reset().await;
    let pending = wow.client.wow_authorization(CALLBACK).unwrap();
    let url = pending.authorization_url();
    assert_eq!(url.path(), "/authorize");
    let params = url
        .query_pairs()
        .collect::<std::collections::HashMap<_, _>>();
    assert_eq!(params["scope"], "wow.profile");
    assert_eq!(params["response_type"], "code");
    assert_eq!(params["client_id"], "fixture");
    assert_eq!(params["redirect_uri"], CALLBACK);
    assert!(!url.as_str().contains("secret"));
    assert_eq!(params["state"].len(), 64);
    assert!(!format!("{pending:?}").contains(params["state"].as_ref()));
    let other = wow.client.wow_authorization(CALLBACK).unwrap();
    assert_ne!(other.authorization_url(), url);
    assert!(
        other
            .exchange(&params["state"], "private-code")
            .await
            .is_err()
    );
    assert!(server.received_requests().await.unwrap().is_empty());

    Mock::given(method("POST")).and(path("/token"))
        .and(header("Authorization","Basic Zml4dHVyZTpzZWNyZXQ="))
        .and(wiremock::matchers::body_string("grant_type=authorization_code&redirect_uri=https%3A%2F%2Fexample.invalid%2Fcallback%3Fa%3D1%26b%3D2&code=private%2Bcode"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token":"user-secret","scope":"openid wow.profile","expires_in":3600,"token_type":"Bearer"
        }))).expect(1).mount(&server).await;
    let token = pending
        .exchange(&params["state"], "private+code")
        .await
        .unwrap();
    assert_eq!(token.secret(), "user-secret");
    assert!(!token.remaining().is_zero());
    assert!(!format!("{token:?}").contains("user-secret"));
}

#[tokio::test]
async fn reject_invalid_grants_and_redact_callback_errors() {
    let (server, wow) = setup_with_tokens(0).await;
    server.reset().await;
    for redirect in [
        "http://example.invalid",
        "https://user@example.invalid",
        "https://example.invalid/#fragment",
    ] {
        assert!(wow.client.wow_authorization(redirect).is_err());
    }
    for (scope, time) in [("wow.profile.extra", 1), ("openid", 1), ("wow.profile", 0)] {
        assert!(UserToken::new("private", scope, Duration::from_secs(time)).is_err());
    }
    Mock::given(method("POST"))
        .and(path("/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token":"private","scope":"openid","expires_in":3600,"token_type":"bearer"
        })))
        .expect(1)
        .mount(&server)
        .await;
    let pending = wow.client.wow_authorization(CALLBACK).unwrap();
    let state = pending
        .authorization_url()
        .query_pairs()
        .find(|(k, _)| k == "state")
        .unwrap()
        .1
        .into_owned();
    let error = pending.exchange(&state, "private-code").await.unwrap_err();
    assert!(matches!(error, Error::AccessTokenFetchError(_)));
    assert!(!format!("{error:?} {error}").contains("private"));
}
