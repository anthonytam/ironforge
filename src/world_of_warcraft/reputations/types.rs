use crate::world_of_warcraft::types::common::{Href, Links, ResourceReference, TypeNode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct ReputationFactionIndexResponse {
    pub factions: Vec<FactionSummary>,
    #[serde(rename = "root_factions")]
    pub root_factions: Vec<FactionSummary>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ReputationFactionResponse {
    pub description: String,
    pub id: u32,
    pub name: String,
    #[serde(rename = "reputation_tiers")]
    pub reputation_tiers: ReputationTiersItem,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ReputationTiersIndexResponse {
    #[serde(rename = "reputation_tiers")]
    pub reputation_tiers: Vec<ReputationTier>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ReputationTiersResponse {
    pub faction: Option<FactionSummary>,
    pub id: u32,
    pub tiers: Vec<Tier>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ReputationTier {
    pub key: Key,
    pub id: u32,
    pub name: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ReputationTiersItem {
    pub key: Key,
    pub id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Tier {
    pub id: u32,
    #[serde(rename = "max_value")]
    pub max_value: i32,
    #[serde(rename = "min_value")]
    pub min_value: i32,
    pub name: String,
}

pub use crate::world_of_warcraft::types::common::Href as Key;

#[derive(Debug, Deserialize, Serialize)]
pub struct FactionSummary {
    pub key: Key,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReputationFactionIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    #[serde(rename = "factions")]
    pub reputation_factions: Vec<ReputationFactionSummary>,
    pub root_factions: Vec<ReputationFactionSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReputationFactionSummary {
    pub key: Href,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReputationFaction {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reputation_tiers: Option<ReputationTiersItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_header: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header_shows_bar: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_paragon: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_renown: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub factions: Vec<ReputationFactionSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player_faction: Option<TypeNode>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub renown_tiers: Vec<RenownTier>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReputationTiersIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub reputation_tiers: Vec<ReputationTiersSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReputationTiersSummary {
    pub key: Href,
    pub id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReputationTiers {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub tiers: Vec<Tier>,
    pub faction: Option<FactionSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RenownTier {
    pub level: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rewards: Vec<ResourceReference>,
}
