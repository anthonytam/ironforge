//! Discover US markets first. Download a single large snapshot only on request.
use ironforge::{BlizzardAPIClient, Region, wow_common::AuctionHouseIndex};
use std::{env, error::Error};

fn houses(index: AuctionHouseIndex) {
    for house in index.auctions {
        println!(
            "{}  {}",
            house.id,
            house.name.as_deref().unwrap_or("(unnamed)")
        );
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let edition = args.next().ok_or("Expected classic, era or forever")?;
    let scope = args.next().map(|s| s.parse::<u32>()).transpose()?;
    let house = args.next().map(|s| s.parse::<u32>()).transpose()?;
    if args.next().is_some() {
        return Err("Expected EDITION [REALM_OR_RULESET_ID [HOUSE_ID]]".into());
    }
    let client = BlizzardAPIClient::builder()
        .client_id(env::var("BLIZZARD_CLIENT_ID")?)
        .client_secret(env::var("BLIZZARD_CLIENT_SECRET")?)
        .region(Region::US)
        .build()?;

    match edition.as_str() {
        "classic" | "era" => {
            let wow = if edition == "era" {
                client.world_of_warcraft_classic_era()
            } else {
                client.world_of_warcraft_classic()
            };
            let Some(realm) = scope else {
                for link in wow.connected_realms().index().await?.connected_realms {
                    let url = url::Url::parse(&link.href)?;
                    if let Some(id) = url.path().trim_end_matches('/').rsplit('/').next() {
                        println!("{id}");
                    }
                }
                return Ok(());
            };
            let api = wow.auction_house();
            if let Some(id) = house {
                let snapshot = api.auctions(realm, id).await?;
                println!("{} listings", snapshot.auctions.len());
            } else {
                houses(api.index(realm).await?);
            }
        }
        "forever" => {
            let wow = client.world_of_warcraft_forever();
            let Some(ruleset) = scope else {
                for entry in wow.rulesets().index().await?.rulesets {
                    println!("{}", entry.id);
                }
                return Ok(());
            };
            let api = wow.auction_house();
            if let Some(id) = house {
                let snapshot = api.auctions(ruleset, id).await?;
                println!("{} listings", snapshot.auctions.len());
            } else {
                houses(api.index(ruleset).await?);
            }
        }
        _ => return Err("Expected classic, era or forever".into()),
    }
    Ok(())
}
