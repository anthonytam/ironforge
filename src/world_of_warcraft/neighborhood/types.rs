use crate::world_of_warcraft::types::common::{Links, ResourceReference};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct NeighborhoodMapIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub maps: Vec<ResourceReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NeighborhoodMap {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Neighborhood {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u64,
    pub neighborhood_map: ResourceReference,
    pub neighborhood_name: String,
}
