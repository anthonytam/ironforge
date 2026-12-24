use serde::{Deserialize, Serialize};

use crate::world_of_warcraft::types::common::{Href, Links};

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicKeystoneAffixIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub affixes: Vec<MythicKeystoneAffixSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicKeystoneAffixSummary {
    pub key: Href,
    pub name: Option<String>,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicKeystoneAffix {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: Option<String>,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub media: MythicKeystoneAffixMedia,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicKeystoneAffixMedia {
    pub key: Href,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicKeystoneAffixMediaResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub assets: Vec<MythicKeystoneAffixMediaAsset>,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicKeystoneAffixMediaAsset {
    pub key: String,
    pub value: String,
    pub file_data_id: u32,
}
