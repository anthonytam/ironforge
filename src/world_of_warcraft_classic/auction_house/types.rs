use crate::types::{Href, Links};
pub use crate::wow_common::{AuctionHouseIndex, AuctionHouseReference, AuctionTimeLeft};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Auctions {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: Option<String>,
    pub connected_realm: Href,
    #[serde(default)]
    pub auctions: Vec<Auction>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Auction {
    pub id: u64,
    pub item: AuctionItem,
    pub bid: Option<u64>,
    pub buyout: Option<u64>,
    pub quantity: u64,
    pub time_left: AuctionTimeLeft,
}

/// Classic items may identify a random property and its seed.
#[derive(Debug, Serialize, Deserialize)]
pub struct AuctionItem {
    pub id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rand: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<i64>,
}
