pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{
    WorldOfWarcraftClient,
    azerite_essence::types::{
        AzeriteEssenceDetail, AzeriteEssenceIndex, AzeriteEssenceMedia,
        AzeriteEssenceSearchParameters, AzeriteEssenceSearchResponseItem,
    },
    types::common::SearchResponse,
};

resource!(AzeriteEssenceApi, azerite_essences, {
    index() -> AzeriteEssenceIndex => get_azerite_essence_index;
    get(essence_id: u32) -> AzeriteEssenceDetail => get_azerite_essence;
    media(essence_media_id: u32) -> AzeriteEssenceMedia => get_azerite_essence_media;
    search(params: &AzeriteEssenceSearchParameters) -> SearchResponse<AzeriteEssenceSearchResponseItem> => search_azerite_essences;
});

impl WorldOfWarcraftClient {
    pub async fn get_azerite_essence_index(
        &self,
    ) -> Result<AzeriteEssenceIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/azerite-essence/index".to_string(), "static")
            .await
    }

    pub async fn get_azerite_essence(
        &self,
        essence_id: u32,
    ) -> Result<AzeriteEssenceDetail, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/azerite-essence/{essence_id}"),
                "static",
            )
            .await
    }

    pub async fn get_azerite_essence_media(
        &self,
        essence_media_id: u32,
    ) -> Result<AzeriteEssenceMedia, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/media/azerite-essence/{essence_media_id}"),
                "static",
            )
            .await
    }

    pub async fn search_azerite_essences(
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
        self.search("azerite-essence", "static", &query).await
    }
}

#[cfg(test)]
mod tests;
