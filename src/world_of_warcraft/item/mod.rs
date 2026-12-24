pub mod types;

use super::{
    WorldOfWarcraftClient,
    item::types::{
        Item, ItemClassIndexResponse, ItemClassResponse, ItemMediaResponse, ItemSearchParameters,
        ItemSearchResponse, ItemSetIndexResponse, ItemSetResponse, ItemSubclassResponse,
    },
};
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(ItemApi, items);

impl<'a> ItemApi<'a> {
    /// Fetch item details and any available preview by item ID.
    pub async fn get(&self, id: u32) -> Result<Item, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(format!("/data/wow/item/{id}"), crate::Namespace::Static)
            .await
    }

    /// Fetch icon assets by item ID.
    pub async fn media(&self, id: u32) -> Result<ItemMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/item/{id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List item classes. Pass an entry's ID to [Self::class] to discover subclasses.
    pub async fn class_index(&self) -> crate::Result<ItemClassIndexResponse> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/item-class/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// List item sets. Pass an entry's ID to [Self::set] for details.
    pub async fn set_index(&self) -> crate::Result<ItemSetIndexResponse> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/item-set/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch an item class and its subclasses.
    pub async fn class(&self, class_id: u32) -> Result<ItemClassResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/item-class/{class_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch an item set and its member references.
    pub async fn set(&self, set_id: u32) -> Result<ItemSetResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/item-set/{set_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch a subclass within its parent item class.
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

    /// Search items and return one page of localized matches.
    pub async fn search(
        &self,
        params: &ItemSearchParameters,
    ) -> Result<ItemSearchResponse, BlizzardAPIClientError> {
        self.search_with(&self.search_query(params)).await
    }

    /// Search items one page at a time, starting at the requested page.
    /// Only the client is borrowed. See [`SearchPaginator`](crate::SearchPaginator).
    ///
    /// ```no_run
    /// # use ironforge::world_of_warcraft::item::types::ItemSearchParameters;
    /// # async fn example(wow: &ironforge::WorldOfWarcraftClient, params: &ItemSearchParameters) -> ironforge::Result<()> {
    /// let mut pages = wow.items().search_pages(params).max_pages(2);
    /// while let Some(page) = pages.next_page().await? {
    ///     println!("Page {} of {}", page.page, page.page_count);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn search_pages(
        &self,
        params: &ItemSearchParameters,
    ) -> crate::SearchPaginator<'a, types::ItemSearchResponseItem> {
        Self::SEARCH.pages(self.wow, self.search_query(params))
    }

    /// Fetch one typed page using custom Blizzard search fields and operators.
    pub async fn search_with(
        &self,
        query: &crate::SearchQuery,
    ) -> crate::Result<ItemSearchResponse> {
        Self::SEARCH.fetch(self.wow, query).await
    }

    /// Paginate a custom query. The paginator owns a copy of the query.
    pub fn search_pages_with(
        &self,
        query: &crate::SearchQuery,
    ) -> crate::SearchPaginator<'a, types::ItemSearchResponseItem> {
        Self::SEARCH.pages(self.wow, query.clone())
    }

    const SEARCH: super::search::SearchEndpoint = super::search::SearchEndpoint {
        document: "item",
        namespace: crate::Namespace::Static,
    };

    fn search_query(&self, params: &ItemSearchParameters) -> crate::SearchQuery {
        super::SearchQuery::ordered(params._page, params.orderby.as_deref()).localized(
            "name",
            params.name.as_deref(),
            params.locale.as_deref(),
            self.wow.client.locale(),
        )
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
    ) -> Result<ItemSearchResponse, BlizzardAPIClientError> {
        self.items().search(params).await
    }
}
