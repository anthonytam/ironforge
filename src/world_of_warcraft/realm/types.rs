use serde::{Deserialize, Serialize};

use crate::world_of_warcraft::types::common::{Href, Links, TypeNode};

#[derive(Debug, Serialize, Deserialize)]
pub struct RealmIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub realms: Vec<RealmSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RealmSummary {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Realm {
    #[serde(rename = "_links")]
    pub links: Option<Links>,
    pub id: u32,
    pub region: RealmRegion,
    pub connected_realm: Href,
    pub name: String,
    pub category: String,
    pub locale: String,
    pub timezone: String,
    #[serde(rename = "type")]
    pub realm_type: TypeNode,
    pub is_tournament: bool,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RealmRegion {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct RealmSearchParameters {
    pub _page: Option<u32>,
    pub orderby: Option<String>,
    pub timezone: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RealmSearchResponseItem {
    pub key: Href,
    pub data: RealmSearchData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RealmSearchData {
    pub id: u32,
    pub name: std::collections::HashMap<String, String>,
    pub slug: String,
    pub timezone: String,
}

/// One page of realm search results.
pub type RealmSearchResponse =
    crate::world_of_warcraft::types::common::SearchResponse<RealmSearchResponseItem>;
