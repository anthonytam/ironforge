//! Models shared by World of Warcraft editions.
use crate::types::{Href, Links};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Auction {
    pub id: u64,
    pub item: AuctionItem,
    pub bid: Option<u64>,
    pub buyout: Option<u64>,
    pub quantity: u64,
    pub unit_price: Option<u64>,
    pub time_left: AuctionTimeLeft,
}

/// Blizzard's remaining-time category, shared by auctions and commodities.
/// Unrecognized strings decode as [Self::UNKNOWN] to keep the snapshot usable.
/// Serializing that fallback writes `UNKNOWN` and loses the original spelling.
#[allow(non_camel_case_types)]
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Hash, Clone, Copy, strum::Display)]
pub enum AuctionTimeLeft {
    SHORT,
    MEDIUM,
    LONG,
    VERY_LONG,
    /// A duration introduced after this client was released.
    #[serde(other)]
    UNKNOWN,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuctionItem {
    pub id: u64,
    pub context: Option<u32>,
    pub bonus_lists: Option<Vec<u32>>,
    pub modifiers: Option<Vec<AuctionItemModifier>>,
    pub pet_breed_id: Option<u32>,
    pub pet_level: Option<u32>,
    pub pet_quality_id: Option<u32>,
    pub pet_species_id: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuctionItemModifier {
    #[serde(rename = "type")]
    pub modifier_type: u32,
    #[serde(rename = "value")]
    pub modifier_value: u32,
}

// Accessors borrow the authenticated client. Endpoint implementations live
// directly on the resource structs and need no entry in a forwarding table.
#[cfg(any(
    feature = "wow-retail",
    feature = "wow-classic",
    feature = "wow-forever"
))]
macro_rules! resource {
    ($client:ty, $name:ident, $accessor:ident) => {
        #[doc = concat!("Borrowed access to the `", stringify!($accessor), "` endpoints.")]
        #[derive(Clone, Copy)]
        pub struct $name<'a> {
            wow: &'a $client,
        }

        impl $client {
            #[doc = concat!("Borrow the `", stringify!($accessor), "` endpoints.")]
            pub fn $accessor(&self) -> $name<'_> {
                $name { wow: self }
            }
        }
    };
}

#[cfg(any(
    feature = "wow-retail",
    feature = "wow-classic",
    feature = "wow-forever"
))]
pub(crate) use resource;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TypeNode {
    #[serde(rename = "type")]
    pub type_value: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Realm {
    #[serde(rename = "_links")]
    pub links: Option<Links>,
    pub id: u32,
    pub region: RealmRegion,
    pub connected_realm: Href,
    pub name: String,
    pub category: String,
    pub locale: String,
    pub timezone: String,
    #[serde(rename = "type")]
    pub realm_type: TypeNode,
    pub is_tournament: bool,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RealmRegion {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConnectedRealmsIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub connected_realms: Vec<Href>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealmLockedStatus {
    pub is_locked_for_new_characters: bool,
    pub is_locked_for_pct: bool,
}

/// Houses available on one connected realm or ruleset. Use IDs, as display
/// names may be duplicated or absent.
#[derive(Debug, Serialize, Deserialize)]
pub struct AuctionHouseIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub auctions: Vec<AuctionHouseReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuctionHouseReference {
    pub key: Href,
    pub id: u32,
    pub name: Option<String>,
}
