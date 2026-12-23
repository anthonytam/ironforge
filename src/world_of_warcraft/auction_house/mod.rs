pub mod types;

use super::WorldOfWarcraftClient;
use self::types::Auctions;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(AuctionHouseApi, auction_house, {
    auctions(realm_id: u32) -> Auctions => get_auctions;
    commodities() -> Auctions => get_commodity_auctions;
});

impl WorldOfWarcraftClient {
    pub async fn get_auctions(&self, realm_id: u32) -> Result<Auctions, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/connected-realm/{realm_id}/auctions"),
                "dynamic",
            )
            .await
    }

    pub async fn get_commodity_auctions(&self) -> Result<Auctions, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/auctions/commodities".to_string(), "dynamic")
            .await
    }
}

#[cfg(test)]
mod tests;
