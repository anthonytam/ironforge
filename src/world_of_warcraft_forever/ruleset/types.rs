use crate::{
    types::{Href, Links},
    wow_common::TypeNode,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct RulesetIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub rulesets: Vec<RulesetReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RulesetReference {
    pub id: u32,
    pub key: Href,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Ruleset {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub name: Option<String>,
    pub status: TypeNode,
    pub auctions: Href,
}
