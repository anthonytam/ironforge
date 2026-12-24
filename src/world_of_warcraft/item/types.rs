use crate::world_of_warcraft::character_equipment::types as equipment;
use serde::{Deserialize, Serialize};

use crate::world_of_warcraft::types::common::{Color, Href, Links, ResourceReference, TypeNode};

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub items: Vec<ItemSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSummary {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Item {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
    pub quality: TypeNode,
    pub level: u32,
    pub required_level: u32,
    pub media: ItemMedia,
    pub item_class: ItemClass,
    pub item_subclass: ItemSubclass,
    pub inventory_type: TypeNode,
    pub purchase_price: u32,
    pub sell_price: u32,
    pub max_count: u32,
    pub is_equippable: bool,
    pub is_stackable: bool,
    pub preview_item: Option<PreviewItem>,
    pub purchase_quantity: u32,
    pub appearances: Option<Vec<ItemAppearance>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified_crafting: Option<ItemModifiedCrafting>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemMedia {
    pub key: Href,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemClass {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSubclass {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemAppearance {
    pub key: Href,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PreviewItem {
    pub item: ItemReference,
    pub context: Option<u32>,
    #[serde(default)]
    pub bonus_list: Vec<u32>,
    pub quality: TypeNode,
    pub name: String,
    pub media: ItemMedia,
    pub item_class: ItemClass,
    pub item_subclass: ItemSubclass,
    pub inventory_type: TypeNode,
    pub binding: Option<TypeNode>,
    pub unique_equipped: Option<String>,
    pub weapon: Option<Weapon>,
    #[serde(default)]
    pub stats: Vec<ItemStat>,
    #[serde(default)]
    pub spells: Vec<ItemSpell>,
    pub requirements: Option<ItemRequirements>,
    pub level: Option<ItemLevel>,
    pub durability: Option<ItemDurability>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub armor: Option<equipment::CharacterItemArmor>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shield_block: Option<equipment::CharacterItemArmor>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub container_slots: Option<ItemDurability>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crafting_reagent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_subclass_hidden: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified_appearance_id: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modified_crafting_stat: Vec<equipment::CharacterCraftingStat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_description: Option<equipment::CharacterItemNameDescription>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_price: Option<equipment::CharacterItemSellPrice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set: Option<equipment::CharacterItemSet>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipe: Option<Box<ItemRecipe>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemReference {
    pub key: Href,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Weapon {
    pub damage: WeaponDamage,
    pub attack_speed: WeaponAttackSpeed,
    pub dps: WeaponDps,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WeaponDamage {
    pub min_value: u32,
    pub max_value: u32,
    pub display_string: String,
    pub damage_class: TypeNode,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WeaponAttackSpeed {
    pub value: u32,
    pub display_string: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WeaponDps {
    pub value: f64,
    pub display_string: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemStat {
    #[serde(rename = "type")]
    pub stat_type: TypeNode,
    pub value: i32,
    pub is_negated: Option<bool>,
    pub display: ItemStatDisplay,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_equip_bonus: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemStatDisplay {
    pub display_string: String,
    pub color: Color,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSpell {
    pub spell: SpellReference,
    pub description: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SpellReference {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemRequirements {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<ItemRequirement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playable_classes: Option<equipment::CharacterItemClassRequirement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playable_races: Option<equipment::CharacterItemRaceRequirement>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemRequirement {
    pub value: u32,
    pub display_string: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemLevel {
    pub value: u32,
    pub display_string: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemDurability {
    pub value: u32,
    pub display_string: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemMediaResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub assets: Vec<ItemMediaAsset>,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemMediaAsset {
    pub key: String,
    pub value: String,
    pub file_data_id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemClassIndexResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub item_classes: Vec<ItemClass>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSetIndexResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub item_sets: Vec<ResourceReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemClassResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    #[serde(rename = "id")]
    pub class_id: u32,
    pub name: String,
    pub item_subclasses: Vec<ItemSubclassSummary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSubclassSummary {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSetResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
    pub items: Vec<ItemSetItem>,
    pub effects: Vec<ItemSetEffect>,
    pub is_effect_active: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSetItem {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSetEffect {
    pub display_string: String,
    pub required_count: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSubclassResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub item_class: ItemClass,
    #[serde(rename = "id")]
    pub subclass_id: u32,
    pub display_name: String,
    pub verbose_name: Option<String>,
    pub hide_subclass_in_tooltips: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct ItemSearchParameters {
    pub _page: Option<u32>,
    pub locale: Option<String>,
    pub name: Option<String>,
    pub orderby: Option<String>,
}

/// One page of item search results.
pub type ItemSearchResponse =
    crate::world_of_warcraft::types::common::SearchResponse<ItemSearchResponseItem>;

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSearchResponseItem {
    pub key: Href,
    pub data: ItemSearchData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSearchData {
    pub id: u32,
    pub inventory_type: Option<ItemSearchCategory>,
    pub is_equippable: bool,
    pub is_stackable: bool,
    pub item_class: Option<ItemSearchClass>,
    pub item_subclass: Option<ItemSearchSubclass>,
    pub level: u32,
    pub max_count: u32,
    pub media: Option<ItemSearchMedia>,
    pub name: Option<std::collections::HashMap<String, String>>,
    pub purchase_price: u32,
    pub purchase_quantity: u32,
    pub quality: Option<ItemSearchCategory>,
    pub required_level: u32,
    pub sell_price: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub appearances: Vec<ItemSearchAppearance>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSearchClass {
    pub id: u32,
    pub name: std::collections::HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSearchSubclass {
    pub id: u32,
    pub name: std::collections::HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSearchMedia {
    pub id: u32,
}

/// Item search results include category names keyed by locale.
#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSearchCategory {
    #[serde(rename = "type")]
    pub type_value: String,
    pub name: std::collections::HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemSearchAppearance {
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemModifiedCrafting {
    pub id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<ResourceReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemRecipe {
    pub item: PreviewItem,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reagents: Vec<RecipeReagent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reagents_display_string: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RecipeReagent {
    pub key: Href,
    pub id: u32,
    pub name: String,
    pub quantity: u32,
}
