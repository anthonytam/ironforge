pub mod types;

use self::types::Auctions;
use super::WorldOfWarcraftClient;
use crate::api_client::BlizzardAPIClientError;
use crate::client::{ApiResponse, ConditionalResponse, Validators};

resource!(AuctionHouseApi, auction_house);

impl AuctionHouseApi<'_> {
    pub async fn auctions(&self, realm_id: u32) -> Result<Auctions, BlizzardAPIClientError> {
        Ok(self.auctions_with_metadata(realm_id).await?.data)
    }

    pub async fn commodities(&self) -> Result<Auctions, BlizzardAPIClientError> {
        Ok(self.commodities_with_metadata().await?.data)
    }

    pub async fn commodities_with_metadata(
        &self,
    ) -> Result<ApiResponse<Auctions>, BlizzardAPIClientError> {
        self.wow
            .client
            .get_with_metadata("/data/wow/auctions/commodities", crate::Namespace::Dynamic)
            .await
    }

    pub async fn commodities_if_modified(
        &self,
        validators: impl Into<Validators>,
    ) -> Result<ConditionalResponse<Auctions>, BlizzardAPIClientError> {
        self.wow
            .client
            .get_if_modified(
                "/data/wow/auctions/commodities",
                crate::Namespace::Dynamic,
                validators,
            )
            .await
    }

    pub async fn auctions_with_metadata(
        &self,
        realm_id: u32,
    ) -> Result<ApiResponse<Auctions>, BlizzardAPIClientError> {
        self.wow
            .client
            .get_with_metadata(
                &format!("/data/wow/connected-realm/{realm_id}/auctions"),
                crate::Namespace::Dynamic,
            )
            .await
    }

    pub async fn auctions_if_modified(
        &self,
        realm_id: u32,
        validators: impl Into<Validators>,
    ) -> Result<ConditionalResponse<Auctions>, BlizzardAPIClientError> {
        self.wow
            .client
            .get_if_modified(
                &format!("/data/wow/connected-realm/{realm_id}/auctions"),
                crate::Namespace::Dynamic,
                validators,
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

#[cfg(test)]
mod tests;
