//! Each Forever auction house has its own listings and commodities.
pub mod types;
use self::types::{AuctionHouseIndex, Auctions, Commodities};

crate::wow_common::resource!(
    super::WorldOfWarcraftForeverClient,
    AuctionHouseApi,
    auction_house
);

impl AuctionHouseApi<'_> {
    /// Discover auction houses for a ruleset. Multiple houses may share a name.
    pub async fn index(&self, ruleset_id: u32) -> crate::Result<AuctionHouseIndex> {
        self.wow
            .dynamic(format!("/data/wow/ruleset/{ruleset_id}/auctions/index"))
            .await
    }

    /// Download a single house's non-commodity listings. A snapshot can be large.
    pub async fn auctions(&self, ruleset_id: u32, house_id: u32) -> crate::Result<Auctions> {
        self.wow
            .dynamic(format!(
                "/data/wow/ruleset/{ruleset_id}/auctions/{house_id}"
            ))
            .await
    }

    /// Download the selected house's commodity snapshot, including unit prices.
    pub async fn commodities(&self, ruleset_id: u32, house_id: u32) -> crate::Result<Commodities> {
        self.wow
            .dynamic(format!(
                "/data/wow/ruleset/{ruleset_id}/auctions/{house_id}/commodities"
            ))
            .await
    }
}
