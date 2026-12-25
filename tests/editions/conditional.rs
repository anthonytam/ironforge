//! Manual only. Drop the first large snapshot before revalidating it.
use super::support::{application, send};
use ironforge::{ConditionalResponse, Locale, Region, Validators};

fn check<T>(previous: &Validators, result: ConditionalResponse<T>) {
    match result {
        ConditionalResponse::NotModified => eprintln!("HTTP 304 confirmed"),
        ConditionalResponse::Modified(response) => {
            let next = response.validators();
            assert!(
                !next.is_empty() && &next != previous,
                "server returned unchanged data with HTTP 200"
            );
            eprintln!("Snapshot changed between requests (HTTP 200)");
        }
    }
}

#[tokio::test]
#[ignore = "downloads large retail auction snapshots using application credentials"]
async fn retail_snapshots() -> ironforge::Result<()> {
    let client = application(Region::US, Locale::en_US);
    let wow = client.world_of_warcraft();
    let api = wow.auction_house();
    let id = std::env::var("BLIZZARD_CONNECTED_REALM_ID")
        .unwrap_or_else(|_| "11".into())
        .parse()
        .expect("numeric connected realm ID");
    let listings = send(api.auctions_with_metadata(id)).await?.validators();
    assert!(!listings.is_empty());
    check(
        &listings,
        send(api.auctions_if_modified(id, &listings)).await?,
    );
    let commodities = send(api.commodities_with_metadata()).await?.validators();
    assert!(!commodities.is_empty());
    check(
        &commodities,
        send(api.commodities_if_modified(&commodities)).await?,
    );
    Ok(())
}

#[cfg(feature = "wow-forever")]
#[tokio::test]
#[ignore = "downloads large Forever snapshots using application credentials"]
async fn forever_snapshots() -> ironforge::Result<()> {
    let client = application(Region::US, Locale::en_US);
    let wow = client.world_of_warcraft_forever();
    let api = wow.auction_house();
    let ruleset = send(wow.rulesets().index())
        .await?
        .rulesets
        .first()
        .expect("missing ruleset")
        .id;
    let house = send(api.index(ruleset))
        .await?
        .auctions
        .first()
        .expect("missing auction house")
        .id;
    let listings = send(api.auctions_with_metadata(ruleset, house))
        .await?
        .validators();
    assert!(!listings.is_empty());
    check(
        &listings,
        send(api.auctions_if_modified(ruleset, house, &listings)).await?,
    );
    let commodities = send(api.commodities_with_metadata(ruleset, house))
        .await?
        .validators();
    assert!(!commodities.is_empty());
    check(
        &commodities,
        send(api.commodities_if_modified(ruleset, house, &commodities)).await?,
    );
    Ok(())
}
