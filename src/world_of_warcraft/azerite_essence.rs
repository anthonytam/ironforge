use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{
    WorldOfWarcraftClient,
    types::azerite_essence::{
        AzeriteEssenceDetail, AzeriteEssenceIndex, AzeriteEssenceMedia,
        AzeriteEssenceSearchParameters, AzeriteEssenceSearchResponseItem,
    },
    types::common::SearchResponse,
};

resource!(AzeriteEssenceApi, azerite_essences);

impl AzeriteEssenceApi<'_> {
    pub async fn index(
        &self,
    ) -> Result<AzeriteEssenceIndex, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize("/data/wow/azerite-essence/index".to_string(), "static")
            .await
    }

    pub async fn get(
        &self,
        essence_id: u32,
    ) -> Result<AzeriteEssenceDetail, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/data/wow/azerite-essence/{essence_id}"),
                "static",
            )
            .await
    }

    pub async fn media(
        &self,
        essence_media_id: u32,
    ) -> Result<AzeriteEssenceMedia, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/data/wow/media/azerite-essence/{essence_media_id}"),
                "static",
            )
            .await
    }

    pub async fn search(
        &self,
        params: &AzeriteEssenceSearchParameters,
    ) -> Result<SearchResponse<AzeriteEssenceSearchResponseItem>, BlizzardAPIClientError> {
        let mut query = super::SearchQuery::new();
        if let Some(page) = params._page {
            query = query.page(page);
        }
        if let Some(order) = &params.orderby {
            query = query.order_by(order);
        }
        if let Some(value) = &params.allowed_specializations_id {
            query = query.field("allowed_specializations.id", value);
        }
        self.wow.search("azerite-essence", "static", &query).await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use azerite_essences().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_azerite_essence_index(
        &self,
    ) -> Result<AzeriteEssenceIndex, BlizzardAPIClientError> {
        self.azerite_essences().index().await
    }

    #[deprecated(
        note = "Use azerite_essences().get() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_azerite_essence(
        &self,
        essence_id: u32,
    ) -> Result<AzeriteEssenceDetail, BlizzardAPIClientError> {
        self.azerite_essences().get(essence_id).await
    }

    #[deprecated(
        note = "Use azerite_essences().media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_azerite_essence_media(
        &self,
        essence_media_id: u32,
    ) -> Result<AzeriteEssenceMedia, BlizzardAPIClientError> {
        self.azerite_essences().media(essence_media_id).await
    }

    #[deprecated(
        note = "Use azerite_essences().search() instead. This method will be removed in v1.0.0."
    )]
    pub async fn search_azerite_essences(
        &self,
        params: &AzeriteEssenceSearchParameters,
    ) -> Result<SearchResponse<AzeriteEssenceSearchResponseItem>, BlizzardAPIClientError> {
        self.azerite_essences().search(params).await
    }
}

#[cfg(test)]
mod azerite_essence_tests {
    use crate::world_of_warcraft::{test_utils::test_utils::{create_test_client, print_error}, types::azerite_essence::AzeriteEssenceSearchParameters};

    #[tokio::test]
    async fn test_azerite_essence_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Azerite Essence Functions ===");
        
        let azerite_essence_index = client.azerite_essences().index().await;
        print_error(&azerite_essence_index, "get_azerite_essence_index");
        
        let azerite_essence_id = azerite_essence_index.unwrap().azerite_essences.first().unwrap().id;
        let azerite_essence = client.azerite_essences().get(azerite_essence_id).await;
        print_error(&azerite_essence, "get_azerite_essence");
        
        let azerite_essence_media_id = azerite_essence.unwrap().media.id;
        let azerite_essence_media = client.azerite_essences().media(azerite_essence_media_id).await;
        print_error(&azerite_essence_media, "get_azerite_essence_media");
        
        let search_params = AzeriteEssenceSearchParameters {
            _page: Some(1),
            orderby: Some("name".to_string()),
            allowed_specializations_id: Some(65),
        };
        let search_result = client.azerite_essences().search(&search_params).await;
        print_error(&search_result, "search_azerite_essences");
    }
}