//! Classic auctions are scoped to a connected realm and auction house.
pub mod types;
use self::types::{AuctionHouseIndex, Auctions};
use crate::{ApiResponse, ConditionalResponse, Validators};

crate::wow_common::resource!(
    super::WorldOfWarcraftClassicClient,
    AuctionHouseApi,
    auction_house
);

fn index_path(connected_realm_id: u32) -> String {
    format!("/data/wow/connected-realm/{connected_realm_id}/auctions/index")
}

fn auctions_path(connected_realm_id: u32, house_id: u32) -> String {
    format!("/data/wow/connected-realm/{connected_realm_id}/auctions/{house_id}")
}

impl AuctionHouseApi<'_> {
    /// Discover houses by connected realm ID. Listed realms can return HTTP 404.
    pub async fn index(&self, connected_realm_id: u32) -> crate::Result<AuctionHouseIndex> {
        Ok(self.index_with_metadata(connected_realm_id).await?.data)
    }

    /// Like [Self::index], retaining the response headers and status.
    pub async fn index_with_metadata(
        &self,
        connected_realm_id: u32,
    ) -> crate::Result<ApiResponse<AuctionHouseIndex>> {
        self.wow
            .client
            .api_with_metadata(index_path(connected_realm_id), self.wow.dynamic_namespace())
            .await
    }

    /// Poll [Self::index] using validators from this exact resource.
    /// Start with [Validators::default] and keep the previous data on HTTP 304.
    pub async fn index_if_modified(
        &self,
        connected_realm_id: u32,
        validators: &Validators,
    ) -> crate::Result<ConditionalResponse<AuctionHouseIndex>> {
        self.wow
            .client
            .api_if_modified(
                index_path(connected_realm_id),
                self.wow.dynamic_namespace(),
                validators,
            )
            .await
    }

    /// Download one house’s listings. Unavailable snapshots propagate as HTTP errors.
    pub async fn auctions(
        &self,
        connected_realm_id: u32,
        house_id: u32,
    ) -> crate::Result<Auctions> {
        Ok(self
            .auctions_with_metadata(connected_realm_id, house_id)
            .await?
            .data)
    }

    /// Like [Self::auctions], retaining the response headers and status.
    pub async fn auctions_with_metadata(
        &self,
        connected_realm_id: u32,
        house_id: u32,
    ) -> crate::Result<ApiResponse<Auctions>> {
        self.wow
            .client
            .api_with_metadata(
                auctions_path(connected_realm_id, house_id),
                self.wow.dynamic_namespace(),
            )
            .await
    }

    /// Poll [Self::auctions] using validators from this exact resource.
    /// Start with [Validators::default] and keep the previous data on HTTP 304.
    pub async fn auctions_if_modified(
        &self,
        connected_realm_id: u32,
        house_id: u32,
        validators: &Validators,
    ) -> crate::Result<ConditionalResponse<Auctions>> {
        self.wow
            .client
            .api_if_modified(
                auctions_path(connected_realm_id, house_id),
                self.wow.dynamic_namespace(),
                validators,
            )
            .await
    }
}
