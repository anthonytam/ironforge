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
        let mut query = super::SearchQuery::new();
        if let Some(page) = params._page {
            query = query.page(page);
        }
        if let Some(order) = &params.orderby {
            query = query.order_by(order);
        }
        if let Some(value) = &params.tags {
            query = query.field("tags", value);
        }
        self.wow
            .search("media", crate::Namespace::Static, &query)
            .await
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
