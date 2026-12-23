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

resource!(AzeriteEssenceApi, azerite_essences);

impl AzeriteEssenceApi<'_> {
    pub async fn index(&self) -> Result<AzeriteEssenceIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/azerite-essence/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    pub async fn get(
        &self,
        essence_id: u32,
    ) -> Result<AzeriteEssenceDetail, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/azerite-essence/{essence_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    pub async fn media(
        &self,
        essence_media_id: u32,
    ) -> Result<AzeriteEssenceMedia, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/azerite-essence/{essence_media_id}"),
                crate::Namespace::Static,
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
        self.wow
            .search("azerite-essence", crate::Namespace::Static, &query)
            .await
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
mod tests;
