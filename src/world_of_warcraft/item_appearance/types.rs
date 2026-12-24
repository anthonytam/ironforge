use crate::world_of_warcraft::types::common::{
    Href, Links, LocalizedType, MediaReference, ResourceReference, SearchHit, SearchResponse,
    TypeNode,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemAppearance {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub slot: TypeNode,
    pub item_class: ResourceReference,
    pub item_subclass: ResourceReference,
    pub item_display_info_id: u32,
    pub items: Vec<ResourceReference>,
    pub media: MediaReference,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemAppearanceSetIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub appearance_sets: Vec<ResourceReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemAppearanceSet {
    #[serde(rename = "_links")]
    pub links: Links,
    pub id: u32,
    pub set_name: String,
    pub appearances: Vec<AppearanceReference>,
}

pub use crate::world_of_warcraft::item::types::ItemAppearance as AppearanceReference;

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemAppearanceSlotIndex {
    #[serde(rename = "_links")]
    pub links: Links,
    pub slots: Vec<SlotReference>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SlotReference {
    pub key: Href,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemAppearanceSlot {
    #[serde(rename = "_links")]
    pub links: Links,
    pub appearances: Vec<AppearanceReference>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ItemAppearanceSearchParameters {
    pub _page: Option<u32>,
    pub orderby: Option<String>,
    /// Blizzard's `slot.type` filter, for example `HEAD`.
    pub slot_type: Option<String>,
}
pub type ItemAppearanceSearchResponse = SearchResponse<ItemAppearanceSearchResponseItem>;
pub type ItemAppearanceSearchResponseItem = SearchHit<ItemAppearanceSearchData>;

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemAppearanceSearchData {
    pub id: u32,
    pub item_display_info_id: u32,
    pub slot: LocalizedType,
}
