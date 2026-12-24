use serde::{Deserialize, Serialize};

use crate::world_of_warcraft::types::common::{Href, Links, MediaReference};

#[derive(Debug, Serialize, Deserialize)]
pub struct SpellResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
    pub description: String,
    pub media: MediaReference,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SpellMediaResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub assets: Vec<SpellMediaAsset>,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct SpellSearchParameters {
    pub _page: Option<u32>,
    pub locale: Option<String>,
    pub name: Option<String>,
    pub orderby: Option<String>,
}

/// One page of spell search results.
pub type SpellSearchResponse =
    crate::world_of_warcraft::types::common::SearchResponse<SpellSearchResponseItem>;

#[derive(Debug, Serialize, Deserialize)]
pub struct SpellSearchResponseItem {
    pub key: Href,
    pub data: SpellSearchData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SpellSearchData {
    pub id: u32,
    pub media: SpellSearchMedia,
    pub name: Option<std::collections::HashMap<String, String>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SpellSearchMedia {
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SpellMediaAsset {
    pub key: String,
    pub value: String,
    pub file_data_id: u32,
}

#[deprecated(
    since = "0.4.0",
    note = "Use SpellSearchResponseItem instead. This alias will be removed in v1.0.0."
)]
pub type SpellSearchResult = SpellSearchResponseItem;
