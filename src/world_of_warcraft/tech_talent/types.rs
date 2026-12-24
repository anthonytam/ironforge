use crate::world_of_warcraft::talent::types::SpellTooltip;
use crate::world_of_warcraft::types::common::{Links, TypeNode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct TechTalentIndexResponse {
    #[serde(rename = "_links", skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
    pub talents: Vec<TalentSummary>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TechTalentMediaResponse {
    #[serde(rename = "_links", skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prerequisite_talent: Option<TalentSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spell_tooltip: Option<SpellTooltip>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub socket_type: Option<TypeNode>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TechTalentTreeIndexResponse {
    #[serde(rename = "_links", skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
    #[serde(rename = "talent_trees")]
    pub talent_trees: Vec<TalentTree>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TechTalentTreeResponse {
    #[serde(rename = "_links", skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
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
