pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{
    WorldOfWarcraftClient,
    azerite_essence::types::{
        AzeriteEssenceDetail, AzeriteEssenceIndex, AzeriteEssenceMediaResponse,
        AzeriteEssenceSearchParameters, AzeriteEssenceSearchResponse,
    },
};

resource!(AzeriteEssenceApi, azerite_essences);

impl<'a> AzeriteEssenceApi<'a> {
    /// List Azerite essences.
    pub async fn index(&self) -> Result<AzeriteEssenceIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/azerite-essence/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch Azerite essence details by ID.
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

    /// Fetch media assets for the specified Azerite essence ID.
    pub async fn media(
        &self,
        essence_media_id: u32,
    ) -> Result<AzeriteEssenceMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/azerite-essence/{essence_media_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Search Azerite essences and return one page of matches.
    pub async fn search(
        &self,
        params: &AzeriteEssenceSearchParameters,
    ) -> Result<AzeriteEssenceSearchResponse, BlizzardAPIClientError> {
        self.search_with(&self.search_query(params)).await
    }

    /// Search Azerite essences one page at a time, starting at the requested page.
    /// Only the client is borrowed. See [`SearchPaginator`](crate::SearchPaginator).
    ///
    /// ```no_run
    /// # use ironforge::world_of_warcraft::azerite_essence::types::AzeriteEssenceSearchParameters;
    /// # async fn example(wow: &ironforge::WorldOfWarcraftClient, params: &AzeriteEssenceSearchParameters) -> ironforge::Result<()> {
    /// let mut pages = wow.azerite_essences().search_pages(params).max_pages(2);
    /// while let Some(page) = pages.next_page().await? {
    ///     println!("Page {} of {}", page.page, page.page_count);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn search_pages(
        &self,
        params: &AzeriteEssenceSearchParameters,
    ) -> crate::SearchPaginator<'a, types::AzeriteEssenceSearchResponseItem> {
        Self::SEARCH.pages(self.wow, self.search_query(params))
    }

    /// Fetch one typed page using custom Blizzard search fields and operators.
    pub async fn search_with(
        &self,
        query: &crate::SearchQuery,
    ) -> crate::Result<AzeriteEssenceSearchResponse> {
        Self::SEARCH.fetch(self.wow, query).await
    }

    /// Paginate a custom query. The paginator owns a copy of the query.
    pub fn search_pages_with(
        &self,
        query: &crate::SearchQuery,
    ) -> crate::SearchPaginator<'a, types::AzeriteEssenceSearchResponseItem> {
        Self::SEARCH.pages(self.wow, query.clone())
    }

    const SEARCH: super::search::SearchEndpoint = super::search::SearchEndpoint {
        document: "azerite-essence",
        namespace: crate::Namespace::Static,
    };

    fn search_query(&self, params: &AzeriteEssenceSearchParameters) -> crate::SearchQuery {
        let mut query = super::SearchQuery::ordered(params._page, params.orderby.as_deref());
        if let Some(value) = &params.allowed_specializations_id {
            query = query.field("allowed_specializations.id", value);
        }
        query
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
    ) -> Result<AzeriteEssenceMediaResponse, BlizzardAPIClientError> {
        self.azerite_essences().media(essence_media_id).await
    }

    #[deprecated(
        note = "Use azerite_essences().search() instead. This method will be removed in v1.0.0."
    )]
    pub async fn search_azerite_essences(
        &self,
        params: &AzeriteEssenceSearchParameters,
    ) -> Result<AzeriteEssenceSearchResponse, BlizzardAPIClientError> {
        self.azerite_essences().search(params).await
    }
}
