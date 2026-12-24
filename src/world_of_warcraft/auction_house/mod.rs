pub mod types;

use self::types::Auctions;
use super::WorldOfWarcraftClient;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(AuctionHouseApi, auction_house);

impl AuctionHouseApi<'_> {
    /// Download non-commodity auctions for a connected realm. Pass the connected realm
    /// ID, which can differ from the individual realm ID. This snapshot may be large.
    pub async fn auctions(&self, realm_id: u32) -> Result<Auctions, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/connected-realm/{realm_id}/auctions"),
                crate::Namespace::Dynamic,
            )
            .await
    }

    /// Download the region-wide commodity snapshot. Listings use a unit price and
    /// quantity. This response may be large.
    pub async fn commodities(&self) -> Result<Auctions, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/auctions/commodities".to_string(),
                crate::Namespace::Dynamic,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use auction_house().auctions() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_auctions(&self, realm_id: u32) -> Result<Auctions, BlizzardAPIClientError> {
        self.auction_house().auctions(realm_id).await
    }

    #[deprecated(
        note = "Use auction_house().commodities() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_commodity_auctions(&self) -> Result<Auctions, BlizzardAPIClientError> {
        self.auction_house().commodities().await
    }
}
