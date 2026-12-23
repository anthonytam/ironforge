use crate::api_client::BlizzardAPIClientError;

use super::{
    WorldOfWarcraftClient,
    types::media_search::{MediaSearchParameters, MediaSearchResponse},
};

resource!(MediaSearchApi, media, {
    search(params: &MediaSearchParameters) -> MediaSearchResponse => search_media;
});

impl WorldOfWarcraftClient {
    pub async fn search_media(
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
        self.search("media", "static", &query).await
    }
}
