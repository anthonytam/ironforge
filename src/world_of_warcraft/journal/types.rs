use crate::world_of_warcraft::types::common::{
    Href, Links, LocalizedType, ResourceReference, TypeNode,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalEncounterIndexResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub encounters: Vec<JournalEncounterSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalEncounterSummary {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalInstanceSummary {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalEncounterResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
    pub description: Option<String>,
    pub creatures: Vec<JournalEncounterCreature>,
    pub items: Vec<JournalEncounterItem>,
    pub sections: Vec<JournalEncounterSection>,
    pub instance: JournalEncounterInstance,
    pub category: JournalEncounterCategory,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modes: Vec<JournalInstanceModeInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faction: Option<TypeNode>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalEncounterCreature {
    pub name: String,
    pub id: u32,
    pub creature_display: Option<JournalEncounterCreatureDisplay>,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalEncounterCreatureDisplay {
    pub key: Href,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalEncounterItem {
    pub item: JournalEncounterItemInfo,
    pub id: u32,
    pub quantity: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalEncounterItemInfo {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalEncounterSection {
    pub title: String,
    pub id: u32,
    pub body_text: Option<String>,
    pub spell: Option<ResourceReference>,
    pub creature_display: Option<JournalEncounterCreatureDisplay>,
    pub sections: Option<Vec<JournalEncounterSection>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalEncounterInstance {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalEncounterCategory {
    #[serde(rename = "type")]
    pub category_type: String,
    pub name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct JournalEncounterSearchParameters {
    pub _page: Option<u32>,
    pub instance_name: Option<String>,
    pub locale: Option<String>,
    pub orderby: Option<String>,
}

/// One page of journal encounter search results.
pub type JournalEncounterSearchResponse =
    crate::world_of_warcraft::types::common::SearchResponse<JournalEncounterSearchResponseItem>;

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalEncounterSearchResponseItem {
    pub key: Href,
    pub data: JournalEncounterSearchData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalEncounterSearchData {
    pub id: u32,
    pub name: HashMap<String, String>,
    pub description: Option<HashMap<String, String>>,
    pub instance: JournalSearchInstance,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<JournalEncounterCategory>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub creatures: Vec<JournalSearchCreature>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<JournalSearchItem>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modes: Vec<LocalizedType>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<JournalSearchSection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faction: Option<LocalizedType>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalSearchInstance {
    pub id: u32,
    pub name: Option<HashMap<String, String>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalExpansionIndexResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub tiers: Vec<JournalExpansionSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalExpansionSummary {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalExpansionResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
    pub dungeons: Vec<JournalExpansionDungeon>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub raids: Vec<ResourceReference>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub world_bosses: Vec<ResourceReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalExpansionDungeon {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalInstanceIndexResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub instances: Vec<JournalInstanceSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalInstanceResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
    pub map: JournalInstanceMap,
    pub area: Option<JournalInstanceArea>,
    pub description: String,
    pub encounters: Vec<JournalInstanceEncounter>,
    pub expansion: JournalInstanceExpansion,
    pub modes: Vec<JournalInstanceMode>,
    pub media: JournalInstanceMedia,
    pub minimum_level: u32,
    pub category: JournalInstanceCategory,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<JournalInstanceMap>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_index: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalInstanceMap {
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalInstanceArea {
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalInstanceEncounter {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalInstanceExpansion {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalInstanceMode {
    pub mode: JournalInstanceModeInfo,
    pub players: u32,
    pub is_tracked: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_timewalking: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalInstanceModeInfo {
    #[serde(rename = "type")]
    pub mode_type: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalInstanceMedia {
    pub key: Href,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalInstanceCategory {
    #[serde(rename = "type")]
    pub category_type: String,
    pub name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalInstanceMediaResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub assets: Vec<JournalInstanceMediaAsset>,
    pub id: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalInstanceMediaAsset {
    pub file_data_id: Option<u32>,
    pub key: String,
    pub value: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalSearchCreature {
    pub id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creature_display: Option<JournalSearchDisplay>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalSearchDisplay {
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalSearchItem {
    pub id: u32,
    pub item: JournalSearchItemInfo,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalSearchItemInfo {
    pub id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<HashMap<String, String>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct JournalSearchSection {
    pub id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creature_display: Option<JournalSearchDisplay>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<JournalSearchSection>,
}
