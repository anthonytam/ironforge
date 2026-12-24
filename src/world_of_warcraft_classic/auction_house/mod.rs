//! Classic auctions are scoped to a connected realm and auction house.
pub mod types;
use self::types::{AuctionHouseIndex, Auctions};

crate::wow_common::resource!(
    super::WorldOfWarcraftClassicClient,
    AuctionHouseApi,
    auction_house
);

impl AuctionHouseApi<'_> {
    /// Discover houses by connected realm ID. Blizzard may return HTTP 404 even
    /// for a realm listed in the connected realm index.
    pub async fn index(&self, connected_realm_id: u32) -> crate::Result<AuctionHouseIndex> {
        self.wow
            .dynamic(format!(
                "/data/wow/connected-realm/{connected_realm_id}/auctions/index"
            ))
            .await
    }

    /// Download one house's listings. A missing snapshot propagates as an HTTP
    /// error so callers can retain the previous snapshot.
    pub async fn auctions(
        &self,
        connected_realm_id: u32,
        house_id: u32,
    ) -> crate::Result<Auctions> {
        self.wow
            .dynamic(format!(
                "/data/wow/connected-realm/{connected_realm_id}/auctions/{house_id}"
            ))
            .await
    }
}
