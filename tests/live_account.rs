//! Explicit, local-only smoke test. Never print tokens, identifiers or responses.
use ironforge::{BlizzardAPIClient, UserToken};
use std::{env, time::Duration};

#[tokio::test]
#[ignore = "requires a consenting user's wow.profile grant for the US region"]
async fn account_routes() -> ironforge::Result<()> {
    let client = BlizzardAPIClient::builder()
        .client_id(env::var("BLIZZARD_CLIENT_ID").expect("Set BLIZZARD_CLIENT_ID"))
        .client_secret(env::var("BLIZZARD_CLIENT_SECRET").expect("Set BLIZZARD_CLIENT_SECRET"))
        .build()?;
    let token = UserToken::new(
        env::var("BLIZZARD_USER_TOKEN").expect("Set BLIZZARD_USER_TOKEN"),
        "wow.profile",
        Duration::from_secs(60),
    )?;
    let wow = client.world_of_warcraft();
    let account = wow.account(&token);
    let profile = account.summary().await?;
    let character = profile
        .wow_accounts
        .iter()
        .flat_map(|a| &a.characters)
        .find(|c| c.protected_character.is_some())
        .expect("Use an account with a protected character in the US region");
    let protected = account
        .protected_character(character.realm.id, character.id)
        .await?;
    assert!(!protected.fields.is_empty());
    let index = account.collections().await?;
    assert!(index.mounts.is_some());
    account.decor().await?;
    account.heirlooms().await?;
    account.mounts().await?;
    account.pets().await?;
    account.toys().await?;
    account.transmogs().await?;
    Ok(())
}
