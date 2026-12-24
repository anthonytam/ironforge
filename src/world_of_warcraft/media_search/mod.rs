pub mod types;

use crate::api_client::BlizzardAPIClientError;

use self::types::{MediaSearchParameters, MediaSearchResponse};
use super::WorldOfWarcraftClient;

resource!(MediaSearchApi, media);

impl<'a> MediaSearchApi<'a> {
    pub async fn search(
        &self,
        params: &MediaSearchParameters,
    ) -> Result<MediaSearchResponse, BlizzardAPIClientError> {
        self.search_request(params).fetch(self.wow).await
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
        self.search_request(params).pages(self.wow)
    }

    fn search_request(&self, params: &MediaSearchParameters) -> super::search::SearchRequest {
        let mut query = super::SearchQuery::ordered(params._page, params.orderby.as_deref());
        if let Some(value) = &params.tags {
            query = query.field("tags", value);
        }
        super::search::SearchRequest {
            document: "media",
            namespace: crate::Namespace::Static,
            query,
        }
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
