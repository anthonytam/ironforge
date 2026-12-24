pub use crate::wow_common::{ConnectedRealmsIndex, Realm, RealmLockedStatus, RealmRegion};
use crate::{
    types::{Href, Links},
    wow_common::TypeNode,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConnectedRealm {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub has_queue: bool,
    pub status: TypeNode,
    pub population: TypeNode,
    pub realms: Vec<Realm>,
    pub auctions: Href,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pvp_season: Option<Href>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realm_locked_status: Option<RealmLockedStatus>,
}
