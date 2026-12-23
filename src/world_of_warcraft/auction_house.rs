use super::{WorldOfWarcraftClient, types::auction_house::Auctions};
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(AuctionHouseApi, auction_house);

impl AuctionHouseApi<'_> {
    pub async fn auctions(&self, realm_id: u32) -> Result<Auctions, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/data/wow/connected-realm/{realm_id}/auctions"),
                "dynamic",
            )
            .await
    }

    pub async fn commodities(&self) -> Result<Auctions, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize("/data/wow/auctions/commodities".to_string(), "dynamic")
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

#[cfg(test)]
mod auction_house_tests {
    use crate::world_of_warcraft::{test_utils::test_utils::{create_test_client, print_error}, types::connected_realm::ConnectedRealm};

    #[tokio::test]
    async fn test_auction_house_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Auction House Functions ===");
        
        let connected_realm_index = client.connected_realms().index().await.unwrap();
        let connected_realm = connected_realm_index.connected_realms.first().unwrap();
        let connected_realm_id = client.get_href_data::<ConnectedRealm>(connected_realm).await.unwrap().id;
        let result = client.auction_house().auctions(connected_realm_id).await;
        print_error(&result, "get_auctions");

        let commodities_result = client.auction_house().commodities().await;
        print_error(&commodities_result, "get_commodity_auctions");
    }
}