use super::{
    WorldOfWarcraftClient,
    types::common::SearchResponse,
    types::item::{
        Item, ItemClassResponse, ItemMediaResponse, ItemSearchParameters,
        ItemSearchResponseItem, ItemSetResponse, ItemSubclassResponse,
    },
};
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(ItemApi, items, {
    get(id: u32) -> Item => get_item;
    media(id: u32) -> ItemMediaResponse => get_item_media;
    class(class_id: u32) -> ItemClassResponse => get_item_class;
    set(set_id: u32) -> ItemSetResponse => get_item_set;
    subclass(class_id: u32, subclass_id: u32) -> ItemSubclassResponse => get_item_subclass;
    search(params: &ItemSearchParameters) -> SearchResponse<ItemSearchResponseItem> => search_items;
});

impl WorldOfWarcraftClient {
    pub async fn get_item(&self, id: u32) -> Result<Item, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/item/{id}"), "static")
            .await
    }

    pub async fn get_item_media(
        &self,
        id: u32,
    ) -> Result<ItemMediaResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/media/item/{id}"), "static")
            .await
    }

    // TODO: Add item class index
    // pub async fn get_item_class_index(
    //     &self,
    // ) -> Result<ItemClassIndex, BlizzardAPIClientError> {
    //     self.client
    //         .request_and_deserialize("/data/wow/item-class/index".to_string(), "static")
    //         .await
    // }

    pub async fn get_item_class(
        &self,
        class_id: u32,
    ) -> Result<ItemClassResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/item-class/{class_id}"), "static")
            .await
    }

    pub async fn get_item_set(
        &self,
        set_id: u32,
    ) -> Result<ItemSetResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/item-set/{set_id}"), "static")
            .await
    }

    pub async fn get_item_subclass(
        &self,
        class_id: u32,
        subclass_id: u32,
    ) -> Result<ItemSubclassResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/item-class/{class_id}/item-subclass/{subclass_id}"),
                "static",
            )
            .await
    }

    pub async fn search_items(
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
            let locale = params.locale.as_deref().unwrap_or("en_US");
            query = query.field(format!("name.{locale}"), value);
        }
        self.search("item", "static", &query).await
    }
}

#[cfg(test)]
mod item_tests {
    use crate::world_of_warcraft::{test_utils::test_utils::{create_test_client, print_error}, types::item::{ItemSearchParameters, ItemSearchResponseItem}};

    #[tokio::test]
    async fn test_item_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Item Functions ===");
        
        let item_search = client.search_items(&ItemSearchParameters {
            _page: Some(1),
            locale: Some("en_US".to_string()),
            name: Some("Thunderfury".to_string()),
            orderby: Some("id".to_string()),
        }).await;
        print_error(&item_search, "search_items");
        
        let item_search = item_search.unwrap();
        let item_id = client.get_href_data::<ItemSearchResponseItem>(&item_search.results.first().unwrap().key).await.unwrap().data.id;
        let result = client.get_item(item_id).await;
        print_error(&result, "get_item");

        let result = client.get_item_media(item_id).await;
        print_error(&result, "get_item_media");
    }
}   