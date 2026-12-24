use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Default)]
pub struct MediaSearchParameters {
    pub _page: Option<u32>,
    pub orderby: Option<String>,
    pub tags: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MediaSearchResponseItem {
    pub key: Key,
    pub data: MediaSearchData,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MediaSearchData {
    #[serde(default)]
    pub assets: Vec<MediaAsset>,
    pub id: u32,
}

/// One page of media search results.
pub type MediaSearchResponse =
    crate::world_of_warcraft::types::common::SearchResponse<MediaSearchResponseItem>;

pub use crate::world_of_warcraft::types::common::Href as Key;

pub use crate::world_of_warcraft::types::common::MediaAsset;
