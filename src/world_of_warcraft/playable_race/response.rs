//! Existing endpoint response shapes, distinct from the expanded models in types.
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct PlayableRaceResponse {
    pub key: Key,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PlayableRaceIndexResponse {
    pub races: Vec<RaceSummary>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Key {
    pub href: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RaceSummary {
    pub key: Key,
    pub name: String,
    pub id: u32,
}
