use crate::world_of_warcraft::talent::types::TalentTree;
use crate::world_of_warcraft::types::common::{Href, Links, ResourceReference, TypeNode};
use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, Deserialize)]
pub struct PlayableSpecializationResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: String,
    pub gender_description: PlayableSpecializationGenderDescription,
    pub playable_class: PlayableSpecializationClass,
    pub media: PlayableSpecializationMediaReference,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hero_talent_trees: Vec<ResourceReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_type: Option<ResourceReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_stat_type: Option<TypeNode>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pvp_talents: Vec<SpecializationPvpTalent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<TypeNode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spec_talent_tree: Option<TalentTree>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlayableSpecializationMediaReference {
    pub key: Href,
    pub id: u32,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct PlayableSpecializationIndexResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    #[serde(alias = "specializations")]
    pub character_specializations: Vec<PlayableSpecializationSummary>,
    #[serde(default)]
    pub pet_specializations: Vec<PlayableSpecializationSummary>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct PlayableSpecializationMediaResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub assets: Vec<PlayableSpecializationMediaAsset>,
    pub id: u32,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct PlayableSpecializationGenderDescription {
    pub male: String,
    pub female: String,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct PlayableSpecializationClass {
    pub key: Href,
    pub name: String,
    pub id: u32,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct PlayableSpecializationSummary {
    pub key: Href,
    pub name: String,
    pub id: u32,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct PlayableSpecializationMediaAsset {
    pub key: String,
    pub value: String,
    pub file_data_id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SpecializationPvpTalent {
    pub talent: ResourceReference,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spell_tooltip: Option<SpecializationSpellTooltip>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SpecializationSpellTooltip {
    pub cast_time: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cooldown: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_cost: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<String>,
}
