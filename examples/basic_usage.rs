//! Read credentials from the process environment and fetch public game data.
use ironforge::{BlizzardAPIClient, Region};
use std::env;

fn credential(name: &str) -> Result<String, String> {
    env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| format!("Set {name} before running this example"))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = BlizzardAPIClient::builder()
        .client_id(credential("BLIZZARD_CLIENT_ID")?)
        .client_secret(credential("BLIZZARD_CLIENT_SECRET")?)
        .region(Region::US)
        .build()?;
    let wow = client.world_of_warcraft();

    let achievements = wow.achievements().index().await?;
    println!("Found {} achievements", achievements.achievements.len());

    let realms = wow.realms().index().await?;
    if let Some(first) = realms.realms.first() {
        let realm = wow.realms().get(&first.slug).await?;
        println!("{} (ID {})", realm.name, realm.id);
    }
    Ok(())
}
