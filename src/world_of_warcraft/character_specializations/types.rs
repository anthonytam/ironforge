use serde::{Deserialize, Serialize};

use crate::world_of_warcraft::{
    talent::types::{TalentTree, Tooltip},
    types::common::{Href, Links, ResourceReference},
};

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSpecializationsSummaryResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: CharacterSpecializationsCharacter,
    pub specializations: Vec<CharacterSpecialization>,
    pub active_specialization: CharacterActiveSpecialization,
    pub active_hero_talent_tree: Option<ResourceReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSpecializationsCharacter {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub realm: CharacterSpecializationsRealm,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSpecializationsRealm {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSpecialization {
    pub specialization: CharacterSpecializationInfo,
    #[serde(default)]
    pub loadouts: Vec<CharacterLoadout>,
    #[serde(default)]
    pub pvp_talent_slots: Vec<CharacterPvpTalentSlot>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub glyphs: Vec<ResourceReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSpecializationInfo {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterTalent {
    pub talent: CharacterTalentInfo,
    pub spell_tooltip: CharacterTalentSpellTooltip,
    pub column_index: u32,
    pub rank_index: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterTalentInfo {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterTalentSpellTooltip {
    pub spell: CharacterTalentSpellInfo,
    pub description: String,
    pub cast_time: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterTalentSpellInfo {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpTalentSlot {
    pub selected: Option<CharacterPvpTalent>,
    pub slot_number: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpTalent {
    pub talent: CharacterPvpTalentInfo,
    pub spell_tooltip: CharacterPvpTalentSpellTooltip,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpTalentInfo {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpTalentSpellTooltip {
    pub spell: CharacterPvpTalentSpellInfo,
    pub description: String,
    pub cast_time: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cooldown: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_cost: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpTalentSpellInfo {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterActiveSpecialization {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

/// A saved talent allocation for one specialization.
#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterLoadout {
    pub is_active: bool,
    pub talent_loadout_code: String,
    #[serde(default)]
    pub selected_class_talents: Vec<SelectedTalent>,
    #[serde(default)]
    pub selected_spec_talents: Vec<SelectedTalent>,
    #[serde(default)]
    pub selected_hero_talents: Vec<SelectedTalent>,
    pub selected_class_talent_tree: Option<TalentTree>,
    pub selected_spec_talent_tree: Option<TalentTree>,
    pub selected_hero_talent_tree: Option<ResourceReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SelectedTalent {
    pub id: u32,
    pub rank: u32,
    pub default_points: Option<u32>,
    pub tooltip: Option<Tooltip>,
}
