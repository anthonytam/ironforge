use crate::world_of_warcraft::types::common::{Href, Links, ResourceReference, TypeNode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct TitleIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub titles: Vec<TitleSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TitleSummary {
    pub key: Href,
    pub id: u32,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Title {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
    pub gender_name: TitleGenderName,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<TitleSource>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TitleGenderName {
    pub male: String,
    pub female: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TitleSource {
    #[serde(rename = "type")]
    pub source_type: TypeNode,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub achievements: Vec<ResourceReference>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quests: Vec<ResourceReference>,
}
