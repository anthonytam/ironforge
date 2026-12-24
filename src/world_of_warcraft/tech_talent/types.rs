use crate::world_of_warcraft::types::common::Links;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct TechTalentIndexResponse {
    pub talents: Vec<TalentSummary>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TechTalentMediaResponse {
    pub assets: Vec<MediaAsset>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TechTalentResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub description: Option<String>,
    pub name: String,
    pub id: u32,
    #[serde(rename = "display_order")]
    pub display_order: u32,
    pub media: Media,
    #[serde(rename = "talent_tree")]
    pub talent_tree: TalentTree,
    pub tier: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TechTalentTreeIndexResponse {
    #[serde(rename = "talent_trees")]
    pub talent_trees: Vec<TalentTree>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TechTalentTreeResponse {
    pub id: u32,
    #[serde(rename = "max_tiers")]
    pub max_tiers: u32,
    #[serde(rename = "playable_class")]
    pub playable_class: Option<ClassSummary>,
    pub talents: Vec<TalentSummary>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Media {
    pub key: Key,
    pub id: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TalentTree {
    pub key: Key,
    pub id: u32,
    pub name: Option<String>,
}

pub use crate::world_of_warcraft::types::common::Href as Key;

pub use crate::world_of_warcraft::types::common::ResourceReference as TalentSummary;

pub use crate::world_of_warcraft::types::common::MediaAsset;

pub use crate::world_of_warcraft::types::common::ResourceReference as ClassSummary;
