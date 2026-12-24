//! Explicit, local-only smoke test. Never print tokens, identifiers or responses.
mod support;
use ironforge::{Locale, Region, UserToken};
use std::{env, time::Duration};
use support::{client, send};

#[tokio::test]
#[ignore = "requires a consenting user's wow.profile grant for the US region"]
async fn account_routes() -> ironforge::Result<()> {
    let token = UserToken::new(
        env::var("BLIZZARD_USER_TOKEN").expect("Set BLIZZARD_USER_TOKEN"),
        "wow.profile",
        Duration::from_secs(60),
    )?;
    let wow = client(Region::US, Locale::en_US);
    let account = wow.account(&token);
    let profile = send(account.summary()).await?;
    let character = profile
        .wow_accounts
        .iter()
        .flat_map(|a| &a.characters)
        .find(|c| c.protected_character.is_some())
        .expect("Use an account with a protected character in the US region");
    let protected = send(account.protected_character(character.realm.id, character.id)).await?;
    assert!(!protected.fields.is_empty());
    let index = send(account.collections()).await?;
    assert!(index.mounts.is_some());
    send(account.decor()).await?;
    send(account.heirlooms()).await?;
    send(account.mounts()).await?;
    send(account.pets()).await?;
    send(account.toys()).await?;
    send(account.transmogs()).await?;
    Ok(())
}
