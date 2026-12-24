use crate::world_of_warcraft::types::common::{Href, ResourceReference, TypeNode};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Links on authenticated documents. These can contain account identifiers.
#[derive(Serialize, Deserialize)]
pub struct AccountLinks {
    #[serde(rename = "self")]
    pub self_link: Href,
    pub user: Option<Href>,
    pub profile: Option<Href>,
}

/// Account data is private. Avoid logging or persisting the full response.
#[derive(Serialize, Deserialize)]
pub struct AccountProfile {
    #[serde(rename = "_links")]
    pub links: AccountLinks,
    pub id: u64,
    #[serde(default)]
    pub wow_accounts: Vec<WowAccount>,
    pub collections: Option<Href>,
    #[serde(default)]
    pub houses: Vec<Href>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Serialize, Deserialize)]
pub struct WowAccount {
    pub id: u64,
    #[serde(default)]
    pub characters: Vec<AccountCharacter>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Serialize, Deserialize)]
pub struct AccountCharacter {
    pub id: u64,
    pub name: String,
    pub realm: AccountRealm,
    pub character: Option<Href>,
    pub protected_character: Option<Href>,
    pub level: Option<u32>,
    pub playable_class: Option<ResourceReference>,
    pub playable_race: Option<ResourceReference>,
    pub faction: Option<TypeNode>,
    pub gender: Option<TypeNode>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Serialize, Deserialize)]
pub struct AccountRealm {
    pub id: u32,
    pub slug: Option<String>,
    pub name: Option<String>,
    pub key: Option<Href>,
}

/// Private character data. Never log location, currency or account identifiers.
#[derive(Serialize, Deserialize)]
pub struct ProtectedCharacter {
    #[serde(rename = "_links")]
    pub links: AccountLinks,
    pub id: u64,
    pub name: String,
    pub character: ProtectedCharacterReference,
    pub wow_account: u64,
    pub money: Option<u64>,
    pub position: Option<CharacterPosition>,
    pub bind_position: Option<CharacterPosition>,
    pub protected_stats: Option<ProtectedStats>,
    #[serde(default)]
    pub houses: Vec<Href>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Serialize, Deserialize)]
pub struct ProtectedCharacterReference {
    pub key: Href,
    pub id: u64,
    pub name: String,
    pub realm: AccountRealm,
}

#[derive(Serialize, Deserialize)]
pub struct CharacterPosition {
    pub map: PositionArea,
    pub zone: Option<PositionArea>,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub facing: Option<f64>,
}

#[derive(Serialize, Deserialize)]
pub struct PositionArea {
    pub id: u32,
    pub name: Option<String>,
}

/// Statistics for the current level and the character's lifetime.
#[derive(Serialize, Deserialize)]
pub struct ProtectedStats {
    pub level_gold_gained: Option<u64>,
    pub level_gold_lost: Option<u64>,
    pub level_item_value_gained: Option<u64>,
    pub level_number_deaths: Option<u64>,
    pub total_gold_gained: Option<u64>,
    pub total_gold_lost: Option<u64>,
    pub total_item_value_gained: Option<u64>,
    pub total_number_deaths: Option<u64>,
}

use crate::world_of_warcraft::character_collections::types::{
    CharacterHeirloom, CharacterMount, CharacterPet, CharacterToy, CollectedDecor, TransmogSlot,
};

#[derive(Serialize, Deserialize)]
pub struct CollectionsIndex {
    #[serde(rename = "_links")]
    pub links: AccountLinks,
    #[serde(alias = "decors")]
    pub decor: Option<Href>,
    pub heirlooms: Option<Href>,
    pub mounts: Option<Href>,
    pub pets: Option<Href>,
    pub toys: Option<Href>,
    pub transmogs: Option<Href>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Serialize, Deserialize)]
pub struct TransmogCollection {
    #[serde(rename = "_links")]
    pub links: AccountLinks,
    #[serde(default)]
    pub appearance_sets: Vec<ResourceReference>,
    #[serde(default)]
    pub slots: Vec<TransmogSlot>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Serialize, Deserialize)]
pub struct DecorCollection {
    #[serde(rename = "_links")]
    pub links: AccountLinks,
    #[serde(default)]
    pub decor_collected: Vec<CollectedDecor>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Serialize, Deserialize)]
pub struct HeirloomCollection {
    #[serde(rename = "_links")]
    pub links: AccountLinks,
    #[serde(default)]
    pub heirlooms: Vec<CharacterHeirloom>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Serialize, Deserialize)]
pub struct MountCollection {
    #[serde(rename = "_links")]
    pub links: AccountLinks,
    #[serde(default)]
    pub mounts: Vec<CharacterMount>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Serialize, Deserialize)]
pub struct PetCollection {
    #[serde(rename = "_links")]
    pub links: AccountLinks,
    #[serde(default)]
    pub pets: Vec<CharacterPet>,
    pub unlocked_battle_pet_slots: Option<u32>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Serialize, Deserialize)]
pub struct ToyCollection {
    #[serde(rename = "_links")]
    pub links: AccountLinks,
    #[serde(default)]
    pub toys: Vec<CharacterToy>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
