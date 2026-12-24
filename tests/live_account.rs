//! Explicit local verification. Never print tokens, identifiers or responses.
mod support;

use ironforge::{BlizzardAPIClient, Locale, Region, UserToken};
use serde_json::{Map, Value};
use std::{collections::BTreeSet, env, time::Duration};
use std::{
    io::Write,
    process::{Command, Stdio},
};
use support::{checked, client, send};
use url::Url;

const COLLECTIONS: [&str; 6] = ["decor", "heirlooms", "mounts", "pets", "toys", "transmogs"];

fn expectations(list: &str) -> Result<BTreeSet<&str>, &'static str> {
    let names: BTreeSet<_> = list.split(',').map(str::trim).collect();
    if names.iter().all(|name| COLLECTIONS.contains(name)) {
        Ok(names)
    } else {
        Err("Expected at least one known collection name")
    }
}

fn verify_collection(
    name: &str,
    expected: &BTreeSet<&str>,
    linked: bool,
    populated: bool,
    extra: &Map<String, Value>,
) -> Result<(), &'static str> {
    if expected.contains(name) && !linked {
        return Err("missing expected collection link");
    }
    if expected.contains(name) && !populated {
        return Err("expected a populated typed collection");
    }
    // Account models preserve unknown fields. A renamed array can otherwise
    // deserialize into extra while the typed collection silently defaults to [].
    if !populated
        && extra
            .values()
            .any(|value| value.as_array().is_some_and(|items| !items.is_empty()))
    {
        return Err("found unmodeled entries alongside an empty typed collection");
    }
    Ok(())
}

// Only accept a query-free configured redirect in this interactive helper.
// PendingAuthorization checks the state before making the exchange request.
fn callback(redirect: &Url, input: &str) -> Option<(String, String)> {
    let mut url = Url::parse(input.trim()).ok()?;
    let (mut state, mut code) = (None, None);
    for (key, value) in url.query_pairs() {
        match key.as_ref() {
            "state" if state.is_none() => state = Some(value.into_owned()),
            "code" if code.is_none() => code = Some(value.into_owned()),
            "state" | "code" | "error" => return None,
            _ => {}
        }
    }
    url.set_query(None);
    if &url != redirect {
        return None;
    }
    Some((
        state.filter(|v| !v.is_empty())?,
        code.filter(|v| !v.trim().is_empty())?,
    ))
}

async fn user_grant(client: &BlizzardAPIClient) -> UserToken {
    if env::var_os("BLIZZARD_TEST_BROWSER").is_none() {
        return UserToken::new(
            env::var("BLIZZARD_USER_TOKEN")
                .expect("Set BLIZZARD_USER_TOKEN or BLIZZARD_TEST_BROWSER"),
            "wow.profile",
            Duration::from_secs(60),
        )
        .expect("Invalid user grant");
    }
    assert!(
        env::var_os("CI").is_none() && env::var_os("BLIZZARD_USER_TOKEN").is_none(),
        "Use browser consent locally without a pre-existing grant"
    );
    let uri = "https://localhost:8765/callback";
    let redirect = Url::parse(uri).unwrap();
    let pending = client
        .wow_authorization(uri)
        .expect("Invalid callback configuration");
    let mut receiver = Command::new("python3")
        .args(["-I", "tests/support/consent.py"])
        .env_clear()
        .env("PATH", env::var_os("PATH").expect("Expected PATH"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("Start local callback receiver");
    writeln!(
        receiver.stdin.take().unwrap(),
        "{}",
        pending.authorization_url()
    )
    .expect("Send authorization request");
    let output = receiver.wait_with_output().expect("Read local callback");
    assert!(output.status.success(), "Local browser consent failed");
    let input =
        std::str::from_utf8(&output.stdout).unwrap_or_else(|_| panic!("Invalid callback encoding"));
    let (state, code) = callback(&redirect, input).expect("Consent denied or invalid callback");
    pending
        .exchange(&state, &code)
        .await
        .unwrap_or_else(|_| panic!("Authorization exchange failed"))
}

#[test]
fn callback_is_bound_to_the_registered_destination_and_decoded_once() {
    let redirect = Url::parse("https://example.invalid/callback").unwrap();
    assert_eq!(
        callback(
            &redirect,
            "https://example.invalid/callback?code=a%2Bb&state=s%2520"
        ),
        Some(("s%20".into(), "a+b".into()))
    );
    for bad in [
        "https://other.invalid/callback?state=s&code=c",
        "https://example.invalid/other?state=s&code=c",
        "https://example.invalid/callback?code=c",
        "https://example.invalid/callback?state=s&code=",
        "https://example.invalid/callback?state=s&code=c&code=d",
        "https://example.invalid/callback?state=s&state=t&code=c",
        "https://example.invalid/callback?state=s&code=c&error=access_denied",
        "https://example.invalid/callback?state=s&code=c#fragment",
    ] {
        assert!(callback(&redirect, bad).is_none());
    }
}

#[tokio::test]
#[ignore = "requires a consenting user's wow.profile grant for the US region"]
async fn account_routes() {
    let list = env::var("BLIZZARD_EXPECT_COLLECTIONS").unwrap_or_else(|_| "mounts".into());
    let expected = expectations(&list).expect("Invalid BLIZZARD_EXPECT_COLLECTIONS");
    let wow = client(Region::US, Locale::en_US);
    let token = user_grant(&wow.client).await;
    let account = wow.account(&token);
    let profile = checked("account summary", account.summary()).await;
    // Prefer higher-level characters. A stale protected link can return 404.
    let mut candidates: Vec<_> = profile
        .wow_accounts
        .iter()
        .flat_map(|a| &a.characters)
        .filter(|c| c.protected_character.is_some())
        .collect();
    candidates.sort_by_key(|c| std::cmp::Reverse(c.level));
    let mut verified = false;
    for character in candidates.into_iter().take(3) {
        match send(account.protected_character(character.realm.id, character.id)).await {
            Ok(protected) => {
                verified = protected.character.id == character.id
                    && protected.character.realm.id == character.realm.id;
                break;
            }
            Err(ironforge::Error::EndpointNotFoundError(_)) => continue,
            Err(error) => {
                if let Some(details) = error.http() {
                    panic!("Protected character returned HTTP {}", details.status);
                }
                panic!("Unable to decode or fetch protected character");
            }
        }
    }
    let index = checked("collection links", account.collections()).await;

    let mut failures = Vec::new();
    if !verified {
        failures.push((
            "protected character",
            "no usable protected document in sample",
        ));
    }
    macro_rules! check {
        ($route:ident, $response:ident => $populated:expr) => {{
            let name = stringify!($route);
            match send(account.$route()).await {
                Ok($response) => {
                    if let Err(reason) = verify_collection(
                        name,
                        &expected,
                        index.$route.is_some(),
                        $populated,
                        &$response.extra,
                    ) {
                        failures.push((name, reason));
                    }
                }
                Err(ironforge::Error::EndpointNotFoundError(_)) => {
                    failures.push((name, "HTTP 404"))
                }
                Err(ironforge::Error::DeserializationError(_)) => {
                    failures.push((name, "unexpected response schema"))
                }
                Err(err) => match err.http() {
                    Some(http) => panic!("{name} returned HTTP {}", http.status),
                    None => panic!("{name} request failed"),
                },
            }
        }};
    }
    check!(decor, data => !data.decor_collected.is_empty());
    check!(heirlooms, data => !data.heirlooms.is_empty());
    check!(mounts, data => !data.mounts.is_empty());
    check!(pets, data => !data.pets.is_empty());
    check!(toys, data => !data.toys.is_empty());
    check!(transmogs, data => !data.appearance_sets.is_empty() || data.slots.iter().any(|slot| !slot.appearances.is_empty()));
    assert!(failures.is_empty(), "Account checks failed: {failures:?}");
}

#[test]
fn only_known_populated_collections_require_entries_and_links() {
    let expected = expectations("mounts, toys").unwrap();
    let extra = Map::new();
    assert!(verify_collection("mounts", &expected, true, true, &extra).is_ok());
    assert!(verify_collection("toys", &expected, true, false, &extra).is_err());
    assert!(verify_collection("mounts", &expected, false, true, &extra).is_err());
    assert!(verify_collection("decor", &expected, false, false, &extra).is_ok());
    for invalid in ["", "mount", "pets,", "pets,unknown"] {
        assert!(expectations(invalid).is_err());
    }
}

#[test]
fn a_renamed_array_must_not_look_like_an_empty_collection() {
    use ironforge::world_of_warcraft::account::types::ToyCollection;
    let response: ToyCollection = serde_json::from_value(serde_json::json!({
        "_links":{"self":{"href":"https://example.invalid/collection"}},
        "renamed_toys":[{"toy":{"id":1}}]
    }))
    .unwrap();
    assert!(response.toys.is_empty());
    assert!(
        verify_collection(
            "toys",
            &expectations("pets").unwrap(),
            true,
            false,
            &response.extra
        )
        .is_err()
    );
}
