use serde::{Deserialize, Serialize};

use crate::world_of_warcraft::types::common::{Href, Links, ResourceReference, TypeNode};

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterCollectionsIndexResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: CharacterCollectionsCharacter,
    #[serde(flatten)]
    pub collections: CharacterCollectionsLinks,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMountsCollectionSummaryResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: Option<CharacterCollectionsCharacter>,
    pub mounts: Vec<CharacterMount>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPetsCollectionSummaryResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: Option<CharacterCollectionsCharacter>,
    pub pets: Vec<CharacterPet>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unlocked_battle_pet_slots: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterToysCollectionSummaryResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: Option<CharacterCollectionsCharacter>,
    pub toys: Vec<CharacterToy>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterHeirloomsCollectionSummaryResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: Option<CharacterCollectionsCharacter>,
    pub heirlooms: Vec<CharacterHeirloom>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterTransmogCollectionSummaryResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: Option<CharacterCollectionsCharacter>,
    pub appearance_sets: Vec<ResourceReference>,
    pub slots: Vec<TransmogSlot>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterCollectionsCharacter {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub realm: CharacterCollectionsRealm,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterCollectionsRealm {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterCollectionsLinks {
    pub mounts: Href,
    pub pets: Href,
    pub toys: Href,
    pub heirlooms: Href,
    #[serde(rename = "transmogs")]
    pub transmog: Href,
    pub decors: Option<Href>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMount {
    pub mount: CharacterMountInfo,
    pub is_favorite: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_useable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_character_specific: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterMountInfo {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPet {
    pub species: CharacterPetSpecies,
    pub level: u32,
    pub quality: CharacterPetQuality,
    pub stats: CharacterPetStats,
    pub creature_display: Option<CharacterPetCreatureDisplay>,
    pub id: u64,
    pub is_favorite: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_slot: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPetSpecies {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPetQuality {
    #[serde(rename = "type")]
    pub quality_type: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPetStats {
    pub species_id: Option<u32>,
    pub breed_id: u32,
    pub pet_quality_id: Option<u32>,
    pub level: Option<u32>,
    pub health: u32,
    pub power: u32,
    pub speed: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPetCreatureDisplay {
    pub key: Href,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterToy {
    pub toy: CharacterToyItem,
    pub has_favorite_appearance: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_favorite: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterToyItem {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterHeirloom {
    pub heirloom: CharacterHeirloomItem,
    pub upgrade: HeirloomUpgrade,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HeirloomUpgrade {
    pub level: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterHeirloomItem {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterHeirloomUpgradeBonus {
    pub upgrade_level: u32,
    pub item_bonus: CharacterHeirloomItemBonus,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterHeirloomItemBonus {
    pub key: Href,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterTransmogAppearance {
    pub item: CharacterTransmogItem,
    pub item_appearance_modifier_id: u32,
    pub transmog_item_appearance_modifier_id: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterTransmogItem {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TransmogSlot {
    pub slot: TypeNode,
    pub appearances: Vec<AppearanceReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AppearanceReference {
    pub key: Href,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterDecorCollectionSummaryResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub decor_collected: Vec<CollectedDecor>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CollectedDecor {
    pub decor: ResourceReference,
    pub quantity: u32,
}
