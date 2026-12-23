//! Existing endpoint response shapes, distinct from the expanded models in types.
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct CharacterHunterPetsSummaryResponse {
    pub character: Character,
    pub hunter_pets: Vec<HunterPet>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Character {
    pub key: Key,
    pub name: String,
    pub id: u32,
    pub realm: Realm,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Key {
    pub href: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Realm {
    pub key: Key,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct HunterPet {
    pub name: String,
    pub level: u32,
    pub creature: Creature,
    pub slot: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Creature {
    pub key: Key,
    pub name: String,
    pub id: u32,
}
