use serde::{Deserialize, Serialize};

use crate::world_of_warcraft::types::common::{Href, Links};

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterProfessionsSummaryResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: CharacterProfessionsCharacter,
    pub primaries: Vec<CharacterProfession>,
    pub secondaries: Vec<CharacterProfession>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterProfessionsCharacter {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub realm: CharacterProfessionsRealm,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterProfessionsRealm {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterProfession {
    pub profession: CharacterProfessionInfo,
    pub skill_points: Option<u32>,
    pub max_skill_points: Option<u32>,
    #[serde(default)]
    pub tiers: Vec<CharacterProfessionTier>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub specialization: Option<ProfessionSpecialization>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterProfessionInfo {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterProfessionTier {
    pub tier: CharacterProfessionTierInfo,
    pub skill_points: u32,
    pub max_skill_points: u32,
    #[serde(default)]
    pub known_recipes: Vec<CharacterProfessionRecipe>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterProfessionTierInfo {
    pub key: Option<Href>,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterProfessionRecipe {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProfessionSpecialization {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<Href>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
