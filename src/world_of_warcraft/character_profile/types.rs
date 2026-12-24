use serde::{Deserialize, Serialize};

use crate::world_of_warcraft::types::common::{Href, Links};

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterProfileResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
    pub gender: CharacterGender,
    pub faction: CharacterFaction,
    pub race: CharacterRace,
    pub character_class: CharacterClass,
    pub active_spec: CharacterSpecialization,
    pub realm: CharacterRealm,
    pub guild: Option<CharacterGuild>,
    pub level: u32,
    pub experience: u32,
    pub achievement_points: u32,
    pub last_login_timestamp: u64,
    pub average_item_level: u32,
    pub equipped_item_level: u32,
    pub active_title: Option<CharacterTitle>,
    pub covenants: Option<Vec<CharacterCovenant>>,
    #[serde(rename = "appearance")]
    pub character_appearance: Href,
    #[serde(rename = "achievements")]
    pub character_achievements: Href,
    pub achievements_statistics: Option<Href>,
    #[serde(rename = "collections")]
    pub character_collections: Href,
    #[serde(rename = "encounters")]
    pub character_encounters: Href,
    #[serde(rename = "equipment")]
    pub character_equipment: Href,
    #[serde(rename = "hunter_pets")]
    pub character_hunter_pets: Option<Href>,
    #[serde(rename = "media")]
    pub character_media: Href,
    #[serde(rename = "mythic_keystone_profile")]
    pub character_mythic_keystone_profile: Href,
    #[serde(rename = "professions")]
    pub character_professions: Href,
    #[serde(rename = "pvp_summary")]
    pub character_pvp_summary: Href,
    #[serde(rename = "quests")]
    pub character_quests: Href,
    #[serde(rename = "reputations")]
    pub character_reputations: Href,
    #[serde(rename = "soulbinds")]
    pub character_soulbinds: Option<Href>,
    #[serde(rename = "specializations")]
    pub character_specializations: Href,
    #[serde(rename = "statistics")]
    pub character_statistics: Href,
    #[serde(rename = "titles")]
    pub character_titles: Href,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub covenant_progress: Option<CharacterCovenantProgress>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_remix: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_search: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub houses: Vec<Href>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterProfileStatusResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub is_valid: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterGender {
    #[serde(rename = "type")]
    pub gender_type: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterFaction {
    #[serde(rename = "type")]
    pub faction_type: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterRace {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterClass {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSpecialization {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterRealm {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterGuild {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub realm: CharacterRealm,
    pub faction: CharacterFaction,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterTitle {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub display_string: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterCovenant {
    pub covenant: CharacterCovenantInfo,
    pub renown_level: u32,
    pub soulbinds: Href,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterCovenantInfo {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterCovenantProgress {
    pub chosen_covenant: CharacterCovenantInfo,
    pub renown_level: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soulbinds: Option<Href>,
}
