use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Links {
    #[serde(rename = "self")]
    pub self_link: Href,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Href {
    pub href: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Color {
    pub r: u32,
    pub g: u32,
    pub b: u32,
    pub a: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TypeNode {
    #[serde(rename = "type")]
    pub type_value: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse<T> {
    pub page: u32,
    #[serde(alias = "page_size")]
    pub page_size: u32,
    #[serde(alias = "max_page_size")]
    pub max_page_size: u32,
    #[serde(alias = "page_count")]
    pub page_count: u32,
    #[serde(alias = "result_count")]
    pub result_count: Option<u32>,
    #[serde(alias = "result_count_capped")]
    pub result_count_capped: Option<bool>,
    pub results: Vec<T>,
}

/// A named resource linked by an API document.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceReference {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

/// A media asset with a required file data ID.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaAsset {
    pub file_data_id: u32,
    pub key: String,
    pub value: String,
}

/// A media reference embedded in a resource detail. Follow `key.href` for assets.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaReference {
    pub key: Href,
    pub id: u32,
}

/// A media document with its own identity, distinct from a link to it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaDocument {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub assets: Vec<MediaDocumentAsset>,
}

/// Some media, including creature displays, omit the file data ID.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaDocumentAsset {
    pub key: String,
    pub value: String,
    pub file_data_id: Option<u32>,
}

/// Leaderboards may identify a faction by type alone.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardFaction {
    #[serde(rename = "type")]
    pub faction_type: String,
    pub name: Option<String>,
}

/// One search hit with its canonical URL and resource-specific data.
#[derive(Debug, Serialize, Deserialize)]
pub struct SearchHit<T> {
    pub key: Href,
    pub data: T,
}

/// A type and its localized display names as returned by search endpoints.
#[derive(Debug, Serialize, Deserialize)]
pub struct LocalizedType {
    #[serde(rename = "type")]
    pub type_value: String,
    pub name: std::collections::HashMap<String, String>,
}
