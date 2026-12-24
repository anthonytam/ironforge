use crate::world_of_warcraft::types::common::{Href, Links, ResourceReference, TypeNode};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Account data is private. Avoid logging or persisting the full response.
#[derive(Serialize, Deserialize)]
pub struct AccountProfile {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u64,
    #[serde(default)]
    pub wow_accounts: Vec<WowAccount>,
    pub collections: Option<Href>,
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

/// Preserve the protected object until its schema can be verified with consent.
#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProtectedCharacter {
    pub fields: Map<String, Value>,
}
