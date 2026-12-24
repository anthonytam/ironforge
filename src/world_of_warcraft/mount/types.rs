use crate::world_of_warcraft::types::common::{Href, Links, ResourceReference, TypeNode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct MountIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub mounts: Vec<MountSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MountSummary {
    pub key: Href,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Mount {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub creature_displays: Vec<MountCreatureDisplay>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<TypeNode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faction: Option<TypeNode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements: Option<MountRequirements>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub should_exclude_if_uncollected: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MountCreatureDisplay {
    pub key: Href,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MountRequirements {
    pub faction: Option<TypeNode>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<ResourceReference>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub races: Vec<ResourceReference>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct MountSearchParameters {
    pub _page: Option<u32>,
    pub locale: Option<String>,
    pub name: Option<String>,
    pub orderby: Option<String>,
}

/// One page of mount search results.
pub type MountSearchResponse =
    crate::world_of_warcraft::types::common::SearchResponse<MountSearchResponseItem>;

#[derive(Debug, Serialize, Deserialize)]
pub struct MountSearchResponseItem {
    pub key: Href,
    pub data: MountSearchData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MountSearchData {
    pub creature_displays: Vec<MountSearchCreatureDisplay>,
    pub faction: Option<MountSearchFaction>,
    pub id: u32,
    pub name: Option<std::collections::HashMap<String, String>>,
    pub source: Option<MountSearchSource>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MountSearchCreatureDisplay {
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MountSearchFaction {
    pub name: std::collections::HashMap<String, String>,
    pub r#type: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MountSearchSource {
    pub name: std::collections::HashMap<String, String>,
    pub r#type: String,
}
