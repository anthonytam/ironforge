use crate::world_of_warcraft::types::common::Links;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct PvpTalentIndexResponse {
    #[serde(rename = "_links", skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
    #[serde(rename = "pvp_talents")]
    pub pvp_talents: Vec<TalentSummary>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PvpTalentResponse {
    #[serde(rename = "_links", skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
    #[serde(rename = "compatible_slots")]
    pub compatible_slots: Vec<u32>,
    pub description: String,
    pub id: u32,
    #[serde(rename = "playable_specialization")]
    pub playable_specialization: SpecializationSummary,
    pub spell: SpellSummary,
    #[serde(rename = "unlock_player_level")]
    pub unlock_player_level: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overrides_spell: Option<OverriddenSpell>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TalentIndexResponse {
    #[serde(rename = "_links", skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
    pub talents: Vec<TalentSummary>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TalentResponse {
    #[serde(rename = "_links", skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
    pub id: u32,
    #[serde(rename = "playable_class")]
    pub playable_class: ClassSummary,
    #[serde(rename = "rank_descriptions")]
    pub rank_descriptions: Vec<RankDescription>,
    pub spell: SpellSummary,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playable_specialization: Option<SpecializationSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overrides_spell: Option<OverriddenSpell>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TalentTreeIndexResponse {
    #[serde(rename = "_links", skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
    #[serde(rename = "class_talent_trees")]
    pub class_talent_trees: Vec<TalentTree>,
    #[serde(rename = "spec_talent_trees")]
    pub spec_talent_trees: Vec<TalentTree>,
    #[serde(default)]
    pub hero_talent_trees: Vec<TalentSummary>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TalentTreeNodesResponse {
    #[serde(rename = "_links", skip_serializing_if = "Option::is_none")]
    pub links: Option<Links>,
    pub id: u32,
    #[serde(rename = "spec_talent_trees")]
    pub spec_talent_trees: Vec<SpecTalentTree>,
    #[serde(rename = "talent_nodes")]
    pub talent_nodes: Vec<TalentNode>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TalentTreeResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub name: String,
    pub id: u32,
    #[serde(rename = "class_talent_nodes")]
    pub class_talent_nodes: Vec<ClassTalentNode>,
    pub media: MediaLink,
    #[serde(rename = "playable_class")]
    pub playable_class: ClassSummary,
    #[serde(rename = "playable_specialization")]
    pub playable_specialization: SpecializationSummary,
    #[serde(rename = "restriction_lines")]
    pub restriction_lines: Vec<RestrictionLine>,
    #[serde(rename = "spec_talent_nodes")]
    pub spec_talent_nodes: Vec<SpecTalentNode>,
    #[serde(default)]
    pub hero_talent_trees: Vec<HeroTalentTree>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct HeroTalentTree {
    pub id: u32,
    pub name: String,
    pub media: MediaLink,
    pub hero_talent_nodes: Vec<SpecTalentNode>,
    pub playable_class: ClassSummary,
    pub playable_specializations: Vec<SpecializationSummary>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ClassTalentNode {
    #[serde(rename = "display_col")]
    pub display_col: u32,
    #[serde(rename = "display_row")]
    pub display_row: u32,
    pub id: u32,
    #[serde(rename = "locked_by")]
    pub locked_by: Option<Vec<u32>>,
    #[serde(rename = "node_type")]
    pub node_type: NodeType,
    pub ranks: Vec<ClassTalentNodeRank>,
    #[serde(rename = "raw_position_x")]
    pub raw_position_x: f64,
    #[serde(rename = "raw_position_y")]
    pub raw_position_y: f64,
    pub unlocks: Option<Vec<u32>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ClassTalentNodeRank {
    #[serde(rename = "choice_of_tooltips")]
    pub choice_of_tooltips: Option<Vec<Tooltip>>,
    #[serde(rename = "default_points")]
    pub default_points: Option<u32>,
    pub rank: u32,
    pub tooltip: Option<Tooltip>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct NodeType {
    pub id: u32,
    #[serde(rename = "type")]
    pub node_type: String,
}

pub use crate::world_of_warcraft::types::common::ResourceReference as ClassSummary;

#[derive(Debug, Deserialize, Serialize)]
pub struct RankDescription {
    pub description: Option<String>,
    pub rank: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RestrictionLine {
    #[serde(rename = "is_for_class")]
    pub is_for_class: bool,
    #[serde(rename = "required_points")]
    pub required_points: u32,
    #[serde(rename = "restricted_row")]
    pub restricted_row: f64,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SpecTalentNode {
    #[serde(rename = "display_col")]
    pub display_col: u32,
    #[serde(rename = "display_row")]
    pub display_row: u32,
    pub id: u32,
    #[serde(rename = "locked_by")]
    pub locked_by: Option<Vec<u32>>,
    #[serde(rename = "node_type")]
    pub node_type: NodeType,
    #[serde(default)]
    pub ranks: Vec<SpecTalentNodeRank>,
    #[serde(rename = "raw_position_x")]
    pub raw_position_x: f64,
    #[serde(rename = "raw_position_y")]
    pub raw_position_y: f64,
    pub unlocks: Option<Vec<u32>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SpecTalentNodeRank {
    pub choice_of_tooltips: Option<Vec<Tooltip>>,
    pub default_points: Option<u32>,
    pub rank: u32,
    pub tooltip: Option<Tooltip>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SpecTalentTree {
    pub key: Key,
    pub name: String,
    pub id: Option<u32>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TalentNode {
    pub locked_by: Option<Vec<u32>>,
    pub unlocks: Option<Vec<u32>>,
    #[serde(rename = "display_col")]
    pub display_col: u32,
    #[serde(rename = "display_row")]
    pub display_row: u32,
    pub id: u32,
    #[serde(rename = "node_type")]
    pub node_type: NodeType,
    #[serde(default)]
    pub ranks: Vec<Rank>,
    #[serde(rename = "raw_position_x")]
    pub raw_position_x: f64,
    #[serde(rename = "raw_position_y")]
    pub raw_position_y: f64,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Rank {
    pub choice_of_tooltips: Option<Vec<Tooltip>>,
    pub default_points: Option<u32>,
    pub rank: u32,
    pub tooltip: Option<Tooltip>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Tooltip {
    #[serde(rename = "spell_tooltip")]
    pub spell_tooltip: SpellTooltip,
    pub talent: TalentSummary,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SpellTooltip {
    #[serde(rename = "cast_time")]
    pub cast_time: String,
    pub cooldown: Option<String>,
    pub description: Option<String>,
    #[serde(rename = "power_cost")]
    pub power_cost: Option<String>,
    pub range: Option<String>,
    pub spell: SpellSummary,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MediaLink {
    pub id: Option<u32>,
    pub key: Key,
}

pub use crate::world_of_warcraft::types::common::Href as Key;

pub use crate::world_of_warcraft::types::common::ResourceReference as TalentSummary;

pub use crate::world_of_warcraft::types::common::ResourceReference as SpecializationSummary;

#[derive(Debug, Deserialize, Serialize)]
pub struct SpellSummary {
    pub key: Key,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TalentTree {
    pub key: Key,
    pub name: String,
    pub id: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OverriddenSpell {
    pub key: Key,
    pub id: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
