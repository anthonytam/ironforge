//! Manual only. Keep both large snapshots out of scheduled jobs and never
//! retain the first in memory while downloading the second.
mod support;
use ironforge::{Locale, Region};
use support::{client, send};

#[tokio::test]
#[ignore = "downloads large auction snapshots with application credentials"]
async fn auction_snapshots() -> ironforge::Result<()> {
    let wow = client(Region::US, Locale::en_US);
    let realm = std::env::var("BLIZZARD_CONNECTED_REALM_ID")
        .unwrap_or_else(|_| "11".into())
        .parse()
        .expect("Expected a numeric connected realm ID");
    let house = wow.auction_house();
    {
        let snapshot = send(house.auctions(realm)).await?;
        assert!(snapshot.connected_realm.is_some());
        assert!(
            snapshot
                .auctions
                .iter()
                .all(|a| a.item.id > 0 && a.quantity > 0)
        );
    }
    let commodities = send(house.commodities()).await?;
    assert!(!commodities.auctions.is_empty());
    assert!(
        commodities
            .auctions
            .iter()
            .all(|a| a.item.id > 0 && a.quantity > 0 && a.unit_price.is_some())
    );
    Ok(())
}
