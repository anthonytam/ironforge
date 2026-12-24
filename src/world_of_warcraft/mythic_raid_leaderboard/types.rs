use serde::{Deserialize, Serialize};

use crate::world_of_warcraft::types::common::{
    Href, LeaderboardFaction, Links, ResourceReference, TypeNode,
};

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicRaidLeaderboardIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub current_leaderboards: Vec<MythicRaidLeaderboardSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicRaidLeaderboardSummary {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicRaidLeaderboard {
    #[serde(rename = "_links")]
    pub links: Links,
    pub slug: String,
    pub criteria_type: String,
    pub entries: Vec<HallOfFameEntry>,
    pub journal_instance: ResourceReference,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HallOfFameEntry {
    pub guild: HallOfFameGuild,
    pub faction: LeaderboardFaction,
    pub timestamp: u64,
    pub region: String,
    pub rank: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HallOfFameGuild {
    pub name: String,
    pub id: u64,
    pub realm: HallOfFameRealm,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HallOfFameRealm {
    pub name: String,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicRaidLeaderboardMap {
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicRaidLeaderboardRealm {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicRaidGroup {
    pub ranking: u32,
    pub duration: u64,
    pub completed_timestamp: u64,
    pub keystone_level: u32,
    pub members: Vec<MythicRaidGroupMember>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicRaidGroupMember {
    pub profile: MythicRaidProfile,
    pub faction: TypeNode,
    pub specialization: MythicRaidSpecialization,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicRaidProfile {
    pub name: String,
    pub id: u32,
    pub realm: MythicRaidRealm,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicRaidRealm {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MythicRaidSpecialization {
    pub key: Href,
    pub name: String,
    pub id: u32,
}
