use crate::world_of_warcraft::types::common::{Href, Links, ResourceReference, TypeNode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub area: Option<QuestArea>,
    pub category: Option<QuestCategorySummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub requirements: QuestRequirements,
    pub rewards: Option<QuestRewards>,
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quest_type: Option<QuestTypeSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_daily: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_weekly: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_repeatable: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestIndexResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub categories: Href,
    pub areas: Href,
    pub types: Href,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestAreaResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area: Option<String>,
    pub quests: Vec<QuestSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestAreaIndexResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub areas: Vec<QuestAreaSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestCategoryResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub category: String,
    pub quests: Vec<QuestSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestCategoryIndexResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub categories: Vec<QuestCategorySummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestTypeResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    #[serde(rename = "type")]
    pub quest_type: String,
    pub quests: Vec<QuestSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestTypeIndexResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub types: Vec<QuestTypeSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestArea {
    pub key: Href,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestRequirements {
    pub min_character_level: Option<u32>,
    pub max_character_level: Option<u32>,
    pub faction: Option<QuestFaction>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub classes: Vec<ResourceReference>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub races: Vec<ResourceReference>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reputations: Vec<QuestReputationRequirement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quests: Option<QuestCondition>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestFaction {
    #[serde(rename = "type")]
    pub faction_type: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestRewards {
    pub experience: Option<u32>,
    pub money: Option<QuestMoney>,
    pub items: Option<QuestRewardItems>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reputations: Vec<QuestReputationReward>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub currency: Vec<QuestReward>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skill: Option<QuestReward>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follower: Option<QuestFollowers>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub honor: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spell: Option<ResourceReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_skill_spell: Option<QuestSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestMoney {
    /// Total reward in copper.
    pub value: u64,
    pub units: QuestMoneyUnits,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestMoneyUnits {
    pub gold: u64,
    pub silver: u32,
    pub copper: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestRewardItems {
    /// Items awarded together.
    #[serde(default)]
    pub items: Vec<QuestRewardItem>,
    /// Alternatives offered to the player.
    #[serde(default)]
    pub choice_of: Vec<QuestRewardItem>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestRewardItem {
    pub item: QuestItem,
    pub quantity: Option<u32>,
    pub requirements: Option<QuestRewardRequirements>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestRewardRequirements {
    #[serde(default)]
    pub playable_specializations: Vec<ResourceReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestItem {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestSummary {
    pub key: Href,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestAreaSummary {
    pub key: Href,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestCategorySummary {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestTypeSummary {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestReward {
    pub reward: ResourceReference,
    pub value: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestReputationRequirement {
    pub faction: ResourceReference,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_reputation: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_reputation: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestCondition {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<QuestCondition>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operator: Option<TypeNode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<QuestSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub must_be_incomplete: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestFollowers {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alliance: Option<QuestFollower>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub horde: Option<QuestFollower>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestFollower {
    pub id: u32,
    pub name: String,
}

pub type QuestReputationReward = QuestReward;
