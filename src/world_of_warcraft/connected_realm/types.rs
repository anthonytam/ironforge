use serde::{Deserialize, Serialize};

use crate::world_of_warcraft::{
    realm::types::Realm,
    types::common::{Href, Links, LocalizedType, SearchHit, SearchResponse, TypeNode},
};

#[derive(Debug, Serialize, Deserialize)]
pub struct ConnectedRealmsIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub connected_realms: Vec<Href>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ConnectedRealm {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub has_queue: bool,
    pub status: TypeNode,
    pub population: TypeNode,
    pub realms: Vec<Realm>,
    pub mythic_leaderboards: Href,
    pub auctions: Href,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realm_locked_status: Option<RealmLockedStatus>,
}

/// Optional filters for the dynamic connected realm search.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ConnectedRealmSearchParameters {
    pub _page: Option<u32>,
    pub orderby: Option<String>,
    /// For example, `UP`.
    pub status_type: Option<String>,
    /// Match a member realm's time zone, for example `America/New_York`.
    pub realms_timezone: Option<String>,
}

pub type ConnectedRealmSearchResponse = SearchResponse<ConnectedRealmSearchResponseItem>;
pub type ConnectedRealmSearchResponseItem = SearchHit<ConnectedRealmSearchData>;

#[derive(Debug, Serialize, Deserialize)]
pub struct ConnectedRealmSearchData {
    pub id: u32,
    pub has_queue: bool,
    pub status: LocalizedType,
    pub population: LocalizedType,
    pub realms: Vec<ConnectedRealmMember>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConnectedRealmMember {
    pub id: u32,
    pub name: std::collections::HashMap<String, String>,
    pub region: ConnectedRealmRegion,
    pub category: std::collections::HashMap<String, String>,
    pub locale: String,
    pub timezone: String,
    #[serde(rename = "type")]
    pub realm_type: LocalizedType,
    pub slug: String,
    pub is_tournament: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConnectedRealmRegion {
    pub id: u32,
    pub name: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealmLockedStatus {
    pub is_locked_for_new_characters: bool,
    pub is_locked_for_pct: bool,
}
