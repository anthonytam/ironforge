use serde::{Deserialize, Serialize};

/// The complete house object, including any links. Its field schema has
/// yet to be verified against a successful live response.
#[derive(Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CharacterHouseResponse {
    pub fields: serde_json::Map<String, serde_json::Value>,
}
