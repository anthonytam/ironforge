use crate::world_of_warcraft::types::common::{Href, Links, TypeNode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpSummaryResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: CharacterPvpCharacter,
    pub honor_level: u32,
    pub honorable_kills: u64,
    #[serde(default)]
    pub brackets: Vec<Href>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pvp_map_statistics: Vec<CharacterPvpMapStatistics>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpBracketStatisticsResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: CharacterPvpCharacter,
    pub bracket: CharacterPvpBracket,
    pub season: CharacterPvpSeason,
    pub tier: CharacterPvpTier,
    pub rating: u32,
    pub season_match_statistics: CharacterPvpSeasonMatchStatistics,
    pub weekly_match_statistics: CharacterPvpWeeklyMatchStatistics,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faction: Option<TypeNode>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpCharacter {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub realm: CharacterPvpRealm,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpRealm {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpBracket {
    pub id: u32,
    #[serde(rename = "type")]
    pub bracket_type: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpSeason {
    pub key: Href,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpTier {
    pub key: Href,
    pub name: Option<String>,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpSeasonMatchStatistics {
    pub played: u32,
    pub won: u32,
    pub lost: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpWeeklyMatchStatistics {
    pub played: u32,
    pub won: u32,
    pub lost: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpMapStatistics {
    pub match_statistics: CharacterPvpSeasonMatchStatistics,
    pub world_map: CharacterPvpMap,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPvpMap {
    pub id: u32,
    pub name: String,
}
