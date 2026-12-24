use crate::world_of_warcraft::types::common::Links;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct PowerTypeIndexResponse {
    #[serde(rename = "_links", skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
    pub power_types: Vec<PowerTypeSummary>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PowerTypeResponse {
    #[serde(rename = "_links", skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
    pub id: u32,
    pub name: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PowerTypeSummary {
    pub key: Key,
    pub name: String,
    pub id: u32,
}

pub use crate::world_of_warcraft::types::common::Href as Key;
