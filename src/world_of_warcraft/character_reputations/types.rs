use serde::{Deserialize, Serialize};

use crate::world_of_warcraft::types::common::{Href, Links};

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterReputationsSummaryResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: CharacterReputationsCharacter,
    pub reputations: Vec<CharacterReputation>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterReputationsCharacter {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub realm: CharacterReputationsRealm,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterReputationsRealm {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterReputation {
    pub faction: CharacterReputationFaction,
    pub standing: CharacterReputationStanding,
    pub paragon: Option<CharacterReputationParagon>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterReputationFaction {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterReputationStanding {
    pub raw: i32,
    pub value: i32,
    pub max: i32,
    pub tier: Option<u32>,
    pub renown_level: Option<u32>,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterReputationParagon {
    pub raw: u32,
    pub value: u32,
    pub max: u32,
    pub threshold: Option<u32>,
}
