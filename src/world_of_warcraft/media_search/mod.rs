pub mod types;

use crate::api_client::BlizzardAPIClientError;

use self::types::{MediaSearchParameters, MediaSearchResponse};
use super::WorldOfWarcraftClient;

resource!(MediaSearchApi, media);

impl MediaSearchApi<'_> {
    pub async fn search(
        &self,
        params: &MediaSearchParameters,
    ) -> Result<MediaSearchResponse, BlizzardAPIClientError> {
        self.search_request(params).fetch(self.wow).await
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
