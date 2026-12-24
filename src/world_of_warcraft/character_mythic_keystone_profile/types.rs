use serde::{Deserialize, Serialize};

use crate::world_of_warcraft::types::common::{Href, Links};

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfileIndexResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: CharacterMythicKeystoneProfileCharacter,
    pub current_period: CharacterMythicKeystoneProfileCurrentPeriod,
    pub seasons: Vec<CharacterMythicKeystoneProfileSeason>,
    pub current_mythic_rating: Option<CharacterMythicKeystoneProfileRating>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneSeasonDetailsResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: CharacterMythicKeystoneProfileCharacter,
    pub season: CharacterMythicKeystoneProfileSeason,
    pub mythic_rating: Option<CharacterMythicKeystoneProfileRating>,
    #[serde(default)]
    pub best_runs: Vec<CharacterMythicKeystoneProfileRun>,
    #[serde(default)]
    pub character_best_runs: Vec<CharacterMythicKeystoneProfileRun>,
    #[serde(default)]
    pub weekly_best_runs: Vec<CharacterMythicKeystoneProfileRun>,
    #[serde(default)]
    pub weekly_runs: Vec<CharacterMythicKeystoneProfileRun>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfileCharacter {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub realm: CharacterMythicKeystoneProfileRealm,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfileRealm {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfileCurrentPeriod {
    pub period: CharacterMythicKeystoneProfilePeriod,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfilePeriod {
    pub key: Href,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfileSeason {
    pub key: Href,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfileRun {
    pub completed_timestamp: u64,
    pub duration: u64,
    pub keystone_level: u32,
    pub keystone_affixes: Vec<CharacterMythicKeystoneProfileAffix>,
    pub members: Vec<CharacterMythicKeystoneProfileMember>,
    pub dungeon: CharacterMythicKeystoneProfileDungeon,
    pub is_completed_within_time: bool,
    pub mythic_rating: CharacterMythicKeystoneProfileRating,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub map_rating: Option<CharacterMythicKeystoneProfileRating>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfileAffix {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfileMember {
    pub character: CharacterMythicKeystoneProfileMemberCharacter,
    pub specialization: CharacterMythicKeystoneProfileMemberSpecialization,
    pub race: CharacterMythicKeystoneProfileMemberRace,
    pub equipped_item_level: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfileMemberCharacter {
    pub name: String,
    pub id: u32,
    pub realm: CharacterMythicKeystoneProfileMemberRealm,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfileMemberRealm {
    pub key: Href,
    pub name: Option<String>,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfileMemberSpecialization {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfileMemberRace {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfileDungeon {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfileRating {
    pub color: CharacterMythicKeystoneProfileRatingColor,
    pub rating: f32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMythicKeystoneProfileRatingColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}
