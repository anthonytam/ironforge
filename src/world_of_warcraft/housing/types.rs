use crate::world_of_warcraft::types::common::{
    Links, ResourceReference, SearchHit, SearchResponse,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
pub struct DecorIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub decor_items: Vec<ResourceReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Decor {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
    /// Blizzard uses the plural key for a single item reference.
    #[serde(rename = "items")]
    pub item: ResourceReference,
    pub default_collection_count: Option<u32>,
    #[serde(default)]
    pub dye_slots: Vec<DyeSlot>,
    #[serde(default, rename = "source")]
    pub sources: Vec<DecorSource>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DyeSlot {
    pub slot_index: u32,
    pub dye_color_category: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DecorSource {
    #[serde(default)]
    pub recipes: Vec<ResourceReference>,
    /// Preserve additional source kinds alongside crafting recipes.
    #[serde(flatten)]
    pub other: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FixtureIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub fixtures: Vec<ResourceReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Fixture {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub hooks: Vec<ResourceReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FixtureHookIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub fixture_hooks: Vec<ResourceReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FixtureHook {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub type_name: String,
    pub parent_fixture: ResourceReference,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RoomIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub rooms: Vec<ResourceReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Room {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct NamedHousingSearchParameters {
    pub _page: Option<u32>,
    pub orderby: Option<String>,
    pub name: Option<String>,
    /// Overrides the client locale for the name filter only.
    pub locale: Option<String>,
}

pub type DecorSearchParameters = NamedHousingSearchParameters;
pub type FixtureSearchParameters = NamedHousingSearchParameters;
pub type RoomSearchParameters = NamedHousingSearchParameters;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct FixtureHookSearchParameters {
    pub _page: Option<u32>,
    pub orderby: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NamedHousingSearchData {
    pub id: u32,
    pub name: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DecorSearchData {
    pub id: u32,
    pub name: HashMap<String, String>,
    pub item: NamedHousingSearchData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FixtureHookSearchData {
    pub id: u32,
}

pub type DecorSearchResponseItem = SearchHit<DecorSearchData>;
pub type DecorSearchResponse = SearchResponse<DecorSearchResponseItem>;
pub type FixtureSearchResponseItem = SearchHit<NamedHousingSearchData>;
pub type FixtureSearchResponse = SearchResponse<FixtureSearchResponseItem>;
pub type RoomSearchResponseItem = SearchHit<NamedHousingSearchData>;
pub type RoomSearchResponse = SearchResponse<RoomSearchResponseItem>;
pub type FixtureHookSearchResponseItem = SearchHit<FixtureHookSearchData>;
pub type FixtureHookSearchResponse = SearchResponse<FixtureHookSearchResponseItem>;
