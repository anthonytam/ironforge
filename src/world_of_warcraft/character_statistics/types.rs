use serde::{Deserialize, Serialize};

use crate::world_of_warcraft::types::common::{Href, Links, ResourceReference};

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterStatisticsSummaryResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: CharacterStatisticsCharacter,
    pub health: u64,
    pub power: u64,
    pub power_type: ResourceReference,
    pub strength: Option<CharacterAttribute>,
    pub agility: Option<CharacterAttribute>,
    pub intellect: Option<CharacterAttribute>,
    pub stamina: Option<CharacterAttribute>,
    pub armor: Option<CharacterAttribute>,
    pub speed: Option<CombatRating>,
    pub melee_crit: Option<CombatRating>,
    pub melee_haste: Option<CombatRating>,
    pub ranged_crit: Option<CombatRating>,
    pub ranged_haste: Option<CombatRating>,
    pub spell_crit: Option<CombatRating>,
    pub spell_haste: Option<CombatRating>,
    pub mastery: Option<CombatRating>,
    pub lifesteal: Option<CombatRating>,
    pub avoidance: Option<CombatRating>,
    pub dodge: Option<CombatRating>,
    pub parry: Option<CombatRating>,
    pub block: Option<CombatRating>,
    pub bonus_armor: Option<i64>,
    pub attack_power: Option<i64>,
    pub spell_power: Option<i64>,
    pub spell_penetration: Option<i64>,
    pub versatility: Option<f64>,
    pub versatility_damage_done_bonus: Option<f64>,
    pub versatility_healing_done_bonus: Option<f64>,
    pub versatility_damage_taken_bonus: Option<f64>,
    pub main_hand_damage_min: Option<f64>,
    pub main_hand_damage_max: Option<f64>,
    pub main_hand_speed: Option<f64>,
    pub main_hand_dps: Option<f64>,
    pub off_hand_damage_min: Option<f64>,
    pub off_hand_damage_max: Option<f64>,
    pub off_hand_speed: Option<f64>,
    pub off_hand_dps: Option<f64>,
    pub mana_regen: Option<f64>,
    pub mana_regen_combat: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub movement_speed: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stagger: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corruption: Option<CharacterCorruption>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterAttribute {
    pub base: i64,
    pub effective: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CombatRating {
    pub rating_bonus: f64,
    pub value: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating_normalized: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterStatisticsCharacter {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub realm: CharacterStatisticsRealm,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterStatisticsRealm {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterStatisticsCategory {
    pub id: u32,
    pub name: String,
    pub sub_categories: Vec<CharacterStatisticsSubCategory>,
    pub statistics: Vec<CharacterStatisticsStatistic>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterStatisticsSubCategory {
    pub id: u32,
    pub name: String,
    pub statistics: Vec<CharacterStatisticsStatistic>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterStatisticsStatistic {
    pub id: u32,
    pub name: String,
    pub quantity: u32,
    pub last_updated_timestamp: u64,
    pub money: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterCorruption {
    pub corruption: i32,
    pub corruption_resistance: i32,
    pub effective_corruption: i32,
}
