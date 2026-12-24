use crate::world_of_warcraft::types::common::Links;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct PvpTierIndexResponse {
    #[serde(rename = "_links", skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
    pub tiers: Vec<TierSummary>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PvpTierResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub name: String,
    pub id: u32,
    pub bracket: Bracket,
    #[serde(rename = "max_rating")]
    pub max_rating: u32,
    pub media: Media,
    #[serde(rename = "min_rating")]
    pub min_rating: u32,
    #[serde(rename = "rating_type")]
    pub rating_type: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PvpTierMediaResponse {
    #[serde(rename = "_links", skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
    pub assets: Vec<MediaAsset>,
    pub id: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Bracket {
    pub id: u32,
    #[serde(rename = "type")]
    pub bracket_type: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Media {
    pub key: Key,
    pub id: u32,
}

pub use crate::world_of_warcraft::types::common::Href as Key;

#[derive(Debug, Deserialize, Serialize)]
pub struct TierSummary {
    pub key: Key,
    pub name: String,
    pub id: u32,
}

pub use crate::world_of_warcraft::types::common::MediaAsset;
