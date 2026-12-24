use crate::world_of_warcraft::types::common::{Href, Links, ResourceReference, TypeNode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct AchievementCategoryIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub categories: Vec<AchievementCategoryEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guild_categories: Vec<AchievementCategoryEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub root_categories: Vec<AchievementCategoryEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AchievementCategoryEntry {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AchievementSummaryCategory {
    #[serde(rename = "_links")]
    pub links: Links,
    pub achievements: Vec<AchievementSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aggregates_by_faction: Option<AchievementFactionAggregates>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_order: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_guild_category: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subcategories: Vec<AchievementCategoryEntry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_category: Option<AchievementCategoryEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AchievementsIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub achievements: Vec<AchievementSummary>,
}

pub use crate::world_of_warcraft::types::common::ResourceReference as AchievementSummary;

#[derive(Debug, Serialize, Deserialize)]
pub struct Achievement {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub category: AchievementCategory,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub points: u32,
    pub is_account_wide: bool,
    pub criteria: Option<AchievementCriteria>,
    pub next_achievement: Option<AchievementNextAchievement>,
    pub media: AchievementMediaReference,
    pub display_order: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prerequisite_achievement: Option<AchievementNextAchievement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_item: Option<ResourceReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_description: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guild_reward_items: Vec<ResourceReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requirements: Option<AchievementRequirements>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AchievementCategory {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AchievementCriteria {
    pub id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub amount: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub child_criteria: Vec<AchievementCriteria>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub achievement: Option<AchievementSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub faction: Option<TypeNode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operator: Option<TypeNode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_progress_bar: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_gold: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AchievementNextAchievement {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AchievementMediaReference {
    pub key: Href,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AchievementMedia {
    #[serde(rename = "_links")]
    pub links: Links,
    pub assets: Vec<AchievementAsset>,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AchievementAsset {
    pub key: String,
    pub value: String,
    pub file_data_id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AchievementFactionAggregates {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alliance: Option<AchievementFaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub horde: Option<AchievementFaction>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AchievementFaction {
    pub points: u32,
    pub quantity: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AchievementRequirements {
    pub faction: TypeNode,
}
