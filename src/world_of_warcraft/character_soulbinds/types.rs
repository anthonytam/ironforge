use serde::{Deserialize, Serialize};

use crate::world_of_warcraft::types::common::{Href, Links, ResourceReference, TypeNode};

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSoulbindsResponse {
    #[serde(rename = "_links")]
    pub links: Links,
    pub character: CharacterSoulbindsCharacter,
    pub chosen_covenant: Option<ResourceReference>,
    pub renown_level: Option<u32>,
    #[serde(default)]
    pub soulbinds: Vec<CharacterSoulbind>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSoulbindsCharacter {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub realm: CharacterSoulbindsRealm,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSoulbindsRealm {
    pub key: Href,
    pub name: String,
    pub id: u32,
    pub slug: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSoulbind {
    pub soulbind: CharacterSoulbindInfo,
    #[serde(default)]
    pub traits: Vec<CharacterSoulbindTrait>,
    #[serde(default)]
    pub is_active: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSoulbindInfo {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSoulbindTrait {
    #[serde(rename = "trait")]
    pub trait_info: Option<CharacterSoulbindTraitInfo>,
    pub tier: u32,
    pub display_order: u32,
    pub conduit_socket: Option<CharacterSoulbindConduitSocket>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSoulbindTraitInfo {
    pub key: Href,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSoulbindConduitSocket {
    #[serde(rename = "type")]
    pub socket_type: TypeNode,
    pub socket: Option<CharacterSoulbindConduitSocketInfo>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSoulbindConduitSocketInfo {
    pub conduit: ResourceReference,
    pub rank: u32,
}
