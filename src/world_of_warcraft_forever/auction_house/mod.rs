//! Each Forever auction house has its own listings and commodities.
pub mod types;
use self::types::{AuctionHouseIndex, Auctions, Commodities};
use crate::{ApiResponse, ConditionalResponse, Validators};

crate::wow_common::resource!(
    super::WorldOfWarcraftForeverClient,
    AuctionHouseApi,
    auction_house
);

fn index_path(ruleset_id: u32) -> String {
    format!("/data/wow/ruleset/{ruleset_id}/auctions/index")
}

fn auctions_path(ruleset_id: u32, house_id: u32) -> String {
    format!("/data/wow/ruleset/{ruleset_id}/auctions/{house_id}")
}

fn commodities_path(ruleset_id: u32, house_id: u32) -> String {
    format!("/data/wow/ruleset/{ruleset_id}/auctions/{house_id}/commodities")
}

impl AuctionHouseApi<'_> {
    /// Discover houses by ruleset ID. Multiple houses can share a name.
    pub async fn index(&self, ruleset_id: u32) -> crate::Result<AuctionHouseIndex> {
        Ok(self.index_with_metadata(ruleset_id).await?.data)
    }

    /// Like [Self::index], retaining the response headers and status.
    pub async fn index_with_metadata(
        &self,
        ruleset_id: u32,
    ) -> crate::Result<ApiResponse<AuctionHouseIndex>> {
        self.wow
            .client
            .api_with_metadata(index_path(ruleset_id), super::DYNAMIC_NAMESPACE)
            .await
    }

    /// Poll [Self::index] using validators from this exact resource.
    /// Start with [Validators::default] and keep the previous data on HTTP 304.
    pub async fn index_if_modified(
        &self,
        ruleset_id: u32,
        validators: &Validators,
    ) -> crate::Result<ConditionalResponse<AuctionHouseIndex>> {
        self.wow
            .client
            .api_if_modified(index_path(ruleset_id), super::DYNAMIC_NAMESPACE, validators)
            .await
    }

    /// Download a single house’s non-commodity listings.
    pub async fn auctions(&self, ruleset_id: u32, house_id: u32) -> crate::Result<Auctions> {
        Ok(self
            .auctions_with_metadata(ruleset_id, house_id)
            .await?
            .data)
    }

    /// Like [Self::auctions], retaining the response headers and status.
    pub async fn auctions_with_metadata(
        &self,
        ruleset_id: u32,
        house_id: u32,
    ) -> crate::Result<ApiResponse<Auctions>> {
        self.wow
            .client
            .api_with_metadata(
                auctions_path(ruleset_id, house_id),
                super::DYNAMIC_NAMESPACE,
            )
            .await
    }

    /// Poll [Self::auctions] using validators from this exact resource.
    /// Start with [Validators::default] and keep the previous data on HTTP 304.
    pub async fn auctions_if_modified(
        &self,
        ruleset_id: u32,
        house_id: u32,
        validators: &Validators,
    ) -> crate::Result<ConditionalResponse<Auctions>> {
        self.wow
            .client
            .api_if_modified(
                auctions_path(ruleset_id, house_id),
                super::DYNAMIC_NAMESPACE,
                validators,
            )
            .await
    }

    /// Download the selected house’s commodity snapshot, including unit prices.
    pub async fn commodities(&self, ruleset_id: u32, house_id: u32) -> crate::Result<Commodities> {
        Ok(self
            .commodities_with_metadata(ruleset_id, house_id)
            .await?
            .data)
    }

    /// Like [Self::commodities], retaining the response headers and status.
    pub async fn commodities_with_metadata(
        &self,
        ruleset_id: u32,
        house_id: u32,
    ) -> crate::Result<ApiResponse<Commodities>> {
        self.wow
            .client
            .api_with_metadata(
                commodities_path(ruleset_id, house_id),
                super::DYNAMIC_NAMESPACE,
            )
            .await
    }

    /// Poll [Self::commodities] using validators from this exact resource.
    /// Start with [Validators::default] and keep the previous data on HTTP 304.
    pub async fn commodities_if_modified(
        &self,
        ruleset_id: u32,
        house_id: u32,
        validators: &Validators,
    ) -> crate::Result<ConditionalResponse<Commodities>> {
        self.wow
            .client
            .api_if_modified(
                commodities_path(ruleset_id, house_id),
                super::DYNAMIC_NAMESPACE,
                validators,
            )
            .await
    }
}
