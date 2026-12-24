use serde::{Deserialize, Serialize};

use crate::world_of_warcraft::types::common::{Href, Links};

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMediaSummaryResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: CharacterMediaCharacter,
    pub assets: Vec<CharacterMediaAsset>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMediaCharacter {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub realm: CharacterMediaRealm,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMediaRealm {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMediaAsset {
    pub key: String,
    pub value: String,
    pub file_data_id: Option<u32>,
}
