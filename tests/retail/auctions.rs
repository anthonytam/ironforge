use super::support::{ENDPOINT, client, send};
use ironforge::{Locale, Region};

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
        let snapshot = ENDPOINT
            .scope("auction_house.auctions", send(house.auctions(realm)))
            .await?;
        assert!(snapshot.connected_realm.is_some());
        assert!(
            snapshot
                .auctions
                .iter()
                .all(|a| a.item.id > 0 && a.quantity > 0)
        );
    }
    let commodities = ENDPOINT
        .scope("auction_house.commodities", send(house.commodities()))
        .await?;
    assert!(!commodities.auctions.is_empty());
    assert!(
        commodities
            .auctions
            .iter()
            .all(|a| a.item.id > 0 && a.quantity > 0 && a.unit_price.is_some())
    );
    Ok(())
}
