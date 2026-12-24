use crate::world_of_warcraft::guild_crest::types::GuildCrestBackground;
use crate::world_of_warcraft::types::common::{
    Href, LeaderboardFaction, Links, MediaReference, ResourceReference, TypeNode,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
    pub realm: GuildRealm,
    pub faction: GuildFaction,
    pub member_count: u32,
    pub roster: Href,
    pub achievement_points: u32,
    pub achievements: GuildAchievements,
    pub created_timestamp: u64,
    pub activity: Option<GuildActivity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crest: Option<GuildCrest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_search: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildRealm {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildFaction {
    #[serde(rename = "type")]
    pub faction_type: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildMember {
    pub character: GuildCharacter,
    pub rank: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildCharacter {
    pub name: String,
    pub id: u32,
    pub realm: GuildCharacterRealm,
    pub level: u32,
    pub playable_class: GuildPlayableClass,
    pub playable_race: GuildPlayableRace,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faction: Option<LeaderboardFaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<Href>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildCharacterRealm {
    pub key: Href,
    pub name: Option<String>,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildPlayableClass {
    pub key: Href,
    pub name: Option<String>,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildPlayableRace {
    pub key: Href,
    pub name: Option<String>,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildAchievements {
    pub href: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildActivity {
    pub href: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildAchievementsResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub guild: GuildAchievementGuild,
    pub total_quantity: u32,
    pub total_points: u32,
    pub achievements: Vec<GuildAchievement>,
    pub category_progress: Vec<GuildCategoryProgress>,
    #[serde(rename = "recent_events", default)]
    pub recent_activity: Vec<GuildRecentActivity>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildAchievementGuild {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub realm: GuildRealm,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faction: Option<GuildFaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildAchievement {
    pub id: u32,
    pub achievement: GuildAchievementInfo,
    pub criteria: Option<GuildAchievementCriteria>,
    pub completed_timestamp: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildAchievementInfo {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildAchievementCriteria {
    pub id: u32,
    pub amount: Option<u64>,
    pub is_completed: bool,
    pub child_criteria: Option<Vec<GuildAchievementCriteria>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildCategoryProgress {
    pub category: GuildCategory,
    pub quantity: u32,
    pub points: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildCategory {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildRecentActivity {
    pub character: Option<GuildActivityCharacter>,
    pub achievement: GuildAchievementInfo,
    pub timestamp: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildActivityCharacter {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub realm: GuildCharacterRealm,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildActivityResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub guild: GuildAchievementGuild,
    #[serde(default)]
    pub activities: Vec<GuildActivityItem>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildActivityItem {
    pub character_achievement: Option<GuildCharacterAchievement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encounter_completed: Option<GuildEncounter>,
    /// Preserve event payloads for other activity types.
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
    pub activity: GuildActivityInfo,
    pub timestamp: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildActivityInfo {
    #[serde(rename = "type")]
    pub activity_type: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildCharacterAchievement {
    pub character: GuildActivityCharacter,
    pub achievement: ResourceReference,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildRosterResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub guild: GuildAchievementGuild,
    pub members: Vec<GuildRosterMember>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildRosterMember {
    pub character: GuildCharacter,
    pub rank: u32,
    pub joined_timestamp: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildCrest {
    pub background: GuildCrestBase,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border: Option<GuildCrestDecoration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emblem: Option<GuildCrestDecoration>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildCrestBase {
    pub color: GuildCrestBackground,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildCrestDecoration {
    pub id: u32,
    pub media: MediaReference,
    pub color: GuildCrestBackground,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GuildEncounter {
    pub encounter: ResourceReference,
    pub mode: TypeNode,
}
