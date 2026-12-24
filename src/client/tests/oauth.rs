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

fn grant(value: &str) -> UserToken {
    UserToken::new(value, "wow.profile", Duration::from_secs(600)).unwrap()
}

fn account_get(route: &str, token: &str) -> wiremock::MockBuilder {
    Mock::given(method("GET"))
        .and(path(route))
        .and(header("Battlenet-Namespace", "profile-us"))
        .and(super::query_param("locale", "en_US"))
        .and(header("Authorization", format!("Bearer {token}")))
}

#[tokio::test]
async fn concurrent_accounts_are_isolated_from_each_other_and_the_app_cache() {
    let (server, wow) = setup_with_tokens(1).await;
    let app_token = wow.client.access_token().await.unwrap();
    for (user, id) in [("first", 1), ("second", 2)] {
        account_get("/profile/user/wow",user)
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "_links":{"self":{"href":"https://example.invalid/account"}},"id":id,
                "wow_accounts":[{"id":3,"characters":[{"realm":{"id":7},"id":5000000000u64,"name":"Example","additional":true}]}]
            }))).expect(1).mount(&server).await;
    }
    account_get(
        "/profile/user/wow/protected-character/7-5000000000",
        "first",
    )
    .respond_with(ResponseTemplate::new(200).set_body_json(json!({
        "_links":{"self":{"href":"https://example.invalid/self"},"user":{"href":"https://example.invalid/user"}},
        "id":5000000000u64,"name":"Example","wow_account":3,
        "character":{"id":5000000000u64,"name":"Example","realm":{"id":7},"key":{"href":"https://example.invalid/character"}},
        "position":{"map":{"id":1},"x":-0.25,"y":0,"z":42.5,"facing":0.75},
        "bind_position":{"map":{"id":2},"zone":{"id":3,"name":"Example"},"x":1,"y":2,"z":3},
        "money":5000000000u64,"protected_stats":{"total_gold_gained":9000000000u64},
        "houses":[{"href":"https://example.invalid/house"}],"example":[42]
    })))
    .expect(1)
    .mount(&server)
    .await;
    let (a, b) = (grant("first"), grant("second"));
    let (first, second) = (wow.account(&a), wow.account(&b));
    let (left, right) = tokio::join!(first.summary(), second.summary());
    let left = left.unwrap();
    assert_eq!(left.id, 1);
    assert_eq!(right.unwrap().id, 2);
    let character = &left.wow_accounts[0].characters[0];
    assert_eq!(character.extra["additional"], true);
    let protected = first
        .protected_character(character.realm.id, character.id)
        .await
        .unwrap();
    assert_eq!(protected.character.id, character.id);
    assert_eq!(protected.money, Some(5000000000));
    assert_eq!(protected.position.unwrap().x, -0.25);
    assert_eq!(protected.bind_position.unwrap().zone.unwrap().id, 3);
    assert_eq!(
        protected.protected_stats.unwrap().total_gold_gained,
        Some(9000000000)
    );
    assert_eq!(protected.houses.len(), 1);
    assert!(protected.links.user.is_some());
    assert_eq!(protected.extra["example"][0], 42);
    assert_eq!(wow.client.access_token().await.unwrap(), app_token);
}

#[tokio::test]
async fn expired_or_rejected_users_never_retry_as_the_application() {
    let (server, mut wow) = setup_with_tokens(0).await;
    wow.client.retry_policy = crate::RetryPolicy::exponential();
    let expired = UserToken::new("expired", "wow.profile", Duration::from_millis(1)).unwrap();
    tokio::time::sleep(Duration::from_millis(5)).await;
    assert!(matches!(
        wow.account(&expired).summary().await,
        Err(Error::AccessTokenExpiredError(_))
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
    for (name, status) in [("revoked", 401), ("forbidden", 403)] {
        account_get("/profile/user/wow", name)
            .respond_with(ResponseTemplate::new(status).set_body_string("private-body"))
            .expect(1)
            .mount(&server)
            .await;
        let err = wow.account(&grant(name)).summary().await.err().unwrap();
        assert_eq!(err.http().unwrap().status, status);
        assert!(!format!("{err:?} {err}").contains("private-body"));
    }
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}

#[tokio::test]
async fn account_collection_routes_are_user_scoped() {
    let (server, wow) = setup_with_tokens(0).await;
    let link = json!({"href":"https://example.invalid/profile"});
    let item = json!({"key":link,"name":"Example","id":4});
    for (suffix, mut body) in [
        ("", json!({"decors":link,"pets":link})),
        (
            "/decor",
            json!({"decor_collected":[{"decor":item,"quantity":3}]}),
        ),
        (
            "/mounts",
            json!({"mounts":[{"mount":item,"is_favorite":true}]}),
        ),
        (
            "/heirlooms",
            json!({"heirlooms":[{"heirloom":item,"upgrade":{"level":2}}]}),
        ),
        (
            "/pets",
            json!({"unlocked_battle_pet_slots":3,"pets":[{"id":5,"species":item,"level":1,"quality":{"type":"RARE","name":"Rare"},"stats":{"breed_id":1,"health":100,"power":2,"speed":4}}]}),
        ),
        ("/toys", json!({"toys":[{"toy":item}]})),
        ("/transmogs", json!({"appearance_sets":[item],"slots":[]})),
    ] {
        body["_links"] = json!({"self":link});
        account_get(
            &format!("/profile/user/wow/collections{suffix}"),
            "collector",
        )
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .expect(1)
        .mount(&server)
        .await;
    }
    let token = grant("collector");
    let account = wow.account(&token);
    let index = account.collections().await.unwrap();
    assert!(index.decor.is_some());
    assert!(index.toys.is_none());
    assert_eq!(
        account.decor().await.unwrap().decor_collected[0].quantity,
        3
    );
    assert_eq!(
        account.mounts().await.unwrap().mounts[0].is_favorite,
        Some(true)
    );
    assert_eq!(
        account.heirlooms().await.unwrap().heirlooms[0]
            .upgrade
            .level,
        2
    );
    let pets = account.pets().await.unwrap();
    assert_eq!(pets.unlocked_battle_pet_slots, Some(3));
    assert_eq!(pets.pets[0].stats.health, 100);
    assert_eq!(account.toys().await.unwrap().toys[0].toy.id, 4);
    assert_eq!(account.transmogs().await.unwrap().appearance_sets[0].id, 4);
}
