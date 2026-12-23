//! Small, credentialed smoke test for CI. Avoid player-specific data and large auction snapshots.
use ironforge::{
    api_client::{BlizzardAPIClient, BlizzardAPIClientError},
    world_of_warcraft::WorldOfWarcraftClient,
};
use std::env;

fn required(name: &str) -> String {
    env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| panic!("Set {name} before running the live Blizzard test"))
}

// Keep OAuth response bodies, request URLs and credentials out of public CI logs.
fn checked<T>(endpoint: &str, result: Result<T, BlizzardAPIClientError>) -> T {
    result.unwrap_or_else(|err| {
        use BlizzardAPIClientError::*;
        let reason = match err {
            AuthenticationError(_) => "authentication rejected",
            AccessTokenFetchError(_)
            | AccessTokenDeserializationError(_)
            | AccessTokenExpiredError(_) => "OAuth token failure",
            DeserializationError(_) => "unexpected response schema",
            RateLimitError(_) => "rate limited",
            NetworkError(_) | RequestTimeoutError(_) => "connection or timeout",
            HttpRequestError(details) => panic!("{endpoint} returned HTTP {}", details.status),
            _ => "API request failed",
        };
        panic!("{endpoint}: {reason}")
    })
}

#[tokio::test]
#[ignore = "requires BLIZZARD_CLIENT_ID and BLIZZARD_CLIENT_SECRET"]
async fn public_game_data() {
    let client = BlizzardAPIClient::builder()
        .client_id(required("BLIZZARD_CLIENT_ID"))
        .client_secret(required("BLIZZARD_CLIENT_SECRET"))
        .build();
    let wow = WorldOfWarcraftClient::get(checked("client setup", client));

    let realms = checked("realm index", wow.realms().index().await);
    let first = realms.realms.first().expect("empty realm index");
    assert!(first.id > 0 && !first.slug.is_empty());
    let realm = checked("realm detail", wow.realms().get(&first.slug).await);
    assert_eq!(realm.id, first.id);
    assert_eq!(realm.slug, first.slug);

    let spec = checked(
        "specialization",
        wow.playable_specializations().get(62).await,
    );
    assert_eq!(spec.id, 62);
    let search = checked(
        "realm search",
        wow.realms().search(&Default::default()).await,
    );
    assert!(!search.results.is_empty());

    let connected = checked(
        "connected realm index",
        wow.connected_realms().index().await,
    );
    assert!(!connected.connected_realms.is_empty());
    let achievements = checked("achievement index", wow.achievements().index().await);
    assert!(!achievements.achievements.is_empty());
}
