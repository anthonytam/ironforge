pub mod types;

use crate::api_client::BlizzardAPIClientError;

use self::types::{MediaSearchParameters, MediaSearchResponse};
use super::WorldOfWarcraftClient;

resource!(MediaSearchApi, media);

impl<'a> MediaSearchApi<'a> {
    /// Search media assets and return one page of matches.
    pub async fn search(
        &self,
        params: &MediaSearchParameters,
    ) -> Result<MediaSearchResponse, BlizzardAPIClientError> {
        self.search_with(&self.search_query(params)).await
    }

    /// Search media one page at a time, starting at the requested page.
    /// Only the client is borrowed. See [`SearchPaginator`](crate::SearchPaginator).
    ///
    /// ```no_run
    /// # use ironforge::world_of_warcraft::media_search::types::MediaSearchParameters;
    /// # async fn example(wow: &ironforge::WorldOfWarcraftClient, params: &MediaSearchParameters) -> ironforge::Result<()> {
    /// let mut pages = wow.media().search_pages(params).max_pages(2);
    /// while let Some(page) = pages.next_page().await? {
    ///     println!("Page {} of {}", page.page, page.page_count);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn search_pages(
        &self,
        params: &MediaSearchParameters,
    ) -> crate::SearchPaginator<'a, types::MediaSearchResponseItem> {
        Self::SEARCH.pages(self.wow, self.search_query(params))
    }

    /// Fetch one typed page using custom Blizzard search fields and operators.
    pub async fn search_with(
        &self,
        query: &crate::SearchQuery,
    ) -> crate::Result<MediaSearchResponse> {
        Self::SEARCH.fetch(self.wow, query).await
    }

    /// Paginate a custom query. The paginator owns a copy of the query.
    pub fn search_pages_with(
        &self,
        query: &crate::SearchQuery,
    ) -> crate::SearchPaginator<'a, types::MediaSearchResponseItem> {
        Self::SEARCH.pages(self.wow, query.clone())
    }

    const SEARCH: super::search::SearchEndpoint = super::search::SearchEndpoint {
        document: "media",
        namespace: crate::Namespace::Static,
    };

    fn search_query(&self, params: &MediaSearchParameters) -> crate::SearchQuery {
        let mut query = super::SearchQuery::ordered(params._page, params.orderby.as_deref());
        if let Some(value) = &params.tags {
            query = query.field("tags", value);
        }
        query
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use media().search() instead. This method will be removed in v1.0.0.")]
    pub async fn search_media(
        &self,
        params: &MediaSearchParameters,
    ) -> Result<MediaSearchResponse, BlizzardAPIClientError> {
        self.media().search(params).await
    }
}
