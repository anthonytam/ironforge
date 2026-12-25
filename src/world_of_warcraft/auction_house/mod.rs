pub mod types;

use self::types::Auctions;
use super::WorldOfWarcraftClient;
use crate::api_client::BlizzardAPIClientError;
use crate::{ApiResponse, ConditionalResponse, Validators};

resource!(AuctionHouseApi, auction_house);

fn auctions_path(realm_id: u32) -> String {
    format!("/data/wow/connected-realm/{realm_id}/auctions")
}

fn commodities_path() -> String {
    "/data/wow/auctions/commodities".into()
}

impl AuctionHouseApi<'_> {
    /// Download listings for a connected realm ID, which can differ from the realm ID.
    pub async fn auctions(&self, realm_id: u32) -> crate::Result<Auctions> {
        Ok(self.auctions_with_metadata(realm_id).await?.data)
    }

    /// Like [Self::auctions], retaining the response headers and status.
    pub async fn auctions_with_metadata(
        &self,
        realm_id: u32,
    ) -> crate::Result<ApiResponse<Auctions>> {
        self.wow
            .client
            .api_with_metadata(auctions_path(realm_id), crate::Namespace::Dynamic)
            .await
    }

    /// Poll [Self::auctions] using validators from this exact resource.
    /// Start with [Validators::default] and keep the previous data on HTTP 304.
    pub async fn auctions_if_modified(
        &self,
        realm_id: u32,
        validators: &Validators,
    ) -> crate::Result<ConditionalResponse<Auctions>> {
        self.wow
            .client
            .api_if_modified(
                auctions_path(realm_id),
                crate::Namespace::Dynamic,
                validators,
            )
            .await
    }

    /// Download the region-wide commodity snapshot with unit prices and quantities.
    pub async fn commodities(&self) -> crate::Result<Auctions> {
        Ok(self.commodities_with_metadata().await?.data)
    }

    /// Like [Self::commodities], retaining the response headers and status.
    pub async fn commodities_with_metadata(&self) -> crate::Result<ApiResponse<Auctions>> {
        self.wow
            .client
            .api_with_metadata(commodities_path(), crate::Namespace::Dynamic)
            .await
    }

    /// Poll [Self::commodities] using validators from this exact resource.
    /// Start with [Validators::default] and keep the previous data on HTTP 304.
    pub async fn commodities_if_modified(
        &self,
        validators: &Validators,
    ) -> crate::Result<ConditionalResponse<Auctions>> {
        self.wow
            .client
            .api_if_modified(commodities_path(), crate::Namespace::Dynamic, validators)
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
