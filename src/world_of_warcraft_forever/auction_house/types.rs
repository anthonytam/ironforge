use crate::types::{Href, Links};
pub use crate::wow_common::{
    Auction, AuctionHouseIndex, AuctionHouseReference, AuctionItem, AuctionItemModifier,
    AuctionTimeLeft,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Auctions {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: Option<String>,
    pub ruleset: Href,
    pub commodities: Href,
    #[serde(default)]
    pub auctions: Vec<Auction>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Commodities {
    #[serde(rename = "_links")]
    pub links: Links,
    #[serde(default)]
    pub auctions: Vec<Auction>,
}
