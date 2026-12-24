use serde::{Deserialize, Serialize};

use crate::types::{Href, Links};
pub use crate::wow_common::{Auction, AuctionItem, AuctionItemModifier, AuctionTimeLeft};

#[derive(Debug, Serialize, Deserialize)]
pub struct Auctions {
    #[serde(rename = "_links")]
    pub links: Links,
    pub connected_realm: Option<Href>,
    pub auctions: Vec<Auction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commodities: Option<Href>,
}
