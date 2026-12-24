use crate::world_of_warcraft::types::common::{Href, Links, MediaReference, TypeNode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ProfessionResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
    pub description: String,
    pub icon: Option<String>,
    #[serde(default)]
    pub skill_tiers: Vec<ProfessionSkillTier>,
    pub media: MediaReference,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub profession_type: Option<TypeNode>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProfessionIndexResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub professions: Vec<ProfessionSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProfessionMediaResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub assets: Vec<ProfessionMediaAsset>,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProfessionSkillTierResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
    pub minimum_skill_level: u32,
    pub maximum_skill_level: u32,
    pub categories: Vec<ProfessionSkillTierCategory>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RecipeResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
    pub description: Option<String>,
    pub media: MediaReference,
    pub reagents: Vec<RecipeReagent>,
    pub crafted_item: Option<RecipeCraftedItem>,
    pub alliance_crafted_item: Option<RecipeCraftedItem>,
    pub horde_crafted_item: Option<RecipeCraftedItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crafted_quantity: Option<CraftedQuantity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modified_crafting_slots: Vec<ModifiedCraftingSlot>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RecipeMediaResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub assets: Vec<RecipeMediaAsset>,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProfessionSkillTier {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProfessionSummary {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProfessionMediaAsset {
    pub key: String,
    pub value: String,
    pub file_data_id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProfessionSkillTierCategory {
    pub name: String,
    pub recipes: Vec<ProfessionRecipe>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProfessionRecipe {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RecipeReagent {
    pub reagent: RecipeReagentItem,
    pub quantity: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RecipeReagentItem {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RecipeCraftedItem {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RecipeMediaAsset {
    pub key: String,
    pub value: String,
    pub file_data_id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CraftedQuantity {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ModifiedCraftingSlot {
    pub display_order: u32,
    pub slot_type: CraftingSlotType,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CraftingSlotType {
    pub key: Href,
    pub id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
