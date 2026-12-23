pub mod types;

use super::{
    WorldOfWarcraftClient,
    item::types::{
        Item, ItemClassResponse, ItemMediaResponse, ItemSearchParameters, ItemSearchResponseItem,
        ItemSetResponse, ItemSubclassResponse,
    },
    types::common::SearchResponse,
};
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(ItemApi, items);

impl ItemApi<'_> {
    pub async fn get(&self, id: u32) -> Result<Item, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(format!("/data/wow/item/{id}"), crate::Namespace::Static)
            .await
    }

    pub async fn media(&self, id: u32) -> Result<ItemMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/item/{id}"),
                crate::Namespace::Static,
            )
            .await
    }

    // TODO: Add item class index
    // pub async fn get_item_class_index(
    //     &self,
    // ) -> Result<ItemClassIndex, BlizzardAPIClientError> {
    //     self.wow.client
    //         .request_and_deserialize("/data/wow/item-class/index".to_string(), crate::Namespace::Static)
    //         .await
    // }

    pub async fn class(&self, class_id: u32) -> Result<ItemClassResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/item-class/{class_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    pub async fn set(&self, set_id: u32) -> Result<ItemSetResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/item-set/{set_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    pub async fn subclass(
        &self,
        class_id: u32,
        subclass_id: u32,
    ) -> Result<ItemSubclassResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/item-class/{class_id}/item-subclass/{subclass_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    pub async fn search(
        &self,
        params: &ItemSearchParameters,
    ) -> Result<SearchResponse<ItemSearchResponseItem>, BlizzardAPIClientError> {
        let mut query = super::SearchQuery::new();
        if let Some(page) = params._page {
            query = query.page(page);
        }
        if let Some(order) = &params.orderby {
            query = query.order_by(order);
        }
        if let Some(value) = &params.name {
            let default_locale = self.wow.client.locale().to_string();
            let locale = params.locale.as_deref().unwrap_or(&default_locale);
            query = query.field(format!("name.{locale}"), value);
        }
        self.wow
            .search("item", crate::Namespace::Static, &query)
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use items().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_item(&self, id: u32) -> Result<Item, BlizzardAPIClientError> {
        self.items().get(id).await
    }

    #[deprecated(note = "Use items().media() instead. This method will be removed in v1.0.0.")]
    pub async fn get_item_media(
        &self,
        id: u32,
    ) -> Result<ItemMediaResponse, BlizzardAPIClientError> {
        self.items().media(id).await
    }

    #[deprecated(note = "Use items().class() instead. This method will be removed in v1.0.0.")]
    pub async fn get_item_class(
        &self,
        class_id: u32,
    ) -> Result<ItemClassResponse, BlizzardAPIClientError> {
        self.items().class(class_id).await
    }

    #[deprecated(note = "Use items().set() instead. This method will be removed in v1.0.0.")]
    pub async fn get_item_set(
        &self,
        set_id: u32,
    ) -> Result<ItemSetResponse, BlizzardAPIClientError> {
        self.items().set(set_id).await
    }

    #[deprecated(note = "Use items().subclass() instead. This method will be removed in v1.0.0.")]
    pub async fn get_item_subclass(
        &self,
        class_id: u32,
        subclass_id: u32,
    ) -> Result<ItemSubclassResponse, BlizzardAPIClientError> {
        self.items().subclass(class_id, subclass_id).await
    }

    #[deprecated(note = "Use items().search() instead. This method will be removed in v1.0.0.")]
    pub async fn search_items(
        &self,
        params: &ItemSearchParameters,
    ) -> Result<SearchResponse<ItemSearchResponseItem>, BlizzardAPIClientError> {
        self.items().search(params).await
    }
}

#[cfg(test)]
mod tests;
