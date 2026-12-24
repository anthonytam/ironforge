pub mod types;

use super::WorldOfWarcraftClient;
use crate::{Namespace, SearchQuery, api_client::ApiRequestHelper};
use types::*;

resource!(ItemAppearanceApi, item_appearances);
super::search::resource_search!(
    ItemAppearanceApi,
    "item-appearance",
    Static,
    ItemAppearanceSearchParameters,
    ItemAppearanceSearchResponse,
    ItemAppearanceSearchResponseItem
);

impl ItemAppearanceApi<'_> {
    fn search_query(&self, params: &ItemAppearanceSearchParameters) -> SearchQuery {
        let mut query = SearchQuery::ordered(params._page, params.orderby.as_deref());
        if let Some(slot) = &params.slot_type {
            query = query.field("slot.type", slot);
        }
        query
    }

    /// Fetch an appearance and the items that share it.
    pub async fn get(&self, id: u32) -> crate::Result<ItemAppearance> {
        self.wow
            .client
            .request_and_deserialize(format!("/data/wow/item-appearance/{id}"), Namespace::Static)
            .await
    }

    /// List appearance sets, distinct from equipment sets on the item resource.
    pub async fn set_index(&self) -> crate::Result<ItemAppearanceSetIndex> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/item-appearance/set/index".into(),
                Namespace::Static,
            )
            .await
    }

    /// Fetch the appearances in a set.
    pub async fn set(&self, id: u32) -> crate::Result<ItemAppearanceSet> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/item-appearance/set/{id}"),
                Namespace::Static,
            )
            .await
    }

    /// Discover available inventory slots through their Blizzard links.
    pub async fn slot_index(&self) -> crate::Result<ItemAppearanceSlotIndex> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/item-appearance/slot/index".into(),
                Namespace::Static,
            )
            .await
    }

    /// List appearances for a slot token such as `HEAD` or `PROFESSION_TOOL`.
    pub async fn slot(&self, slot_type: &str) -> crate::Result<ItemAppearanceSlot> {
        if slot_type.is_empty()
            || !slot_type
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err(crate::Error::ConfigurationError(
                "Invalid item appearance slot".into(),
            ));
        }
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/item-appearance/slot/{slot_type}"),
                Namespace::Static,
            )
            .await
    }
}
