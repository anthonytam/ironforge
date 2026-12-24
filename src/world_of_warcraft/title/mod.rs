pub mod types;

use self::types::{Title, TitleIndex};
use super::WorldOfWarcraftClient;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(TitleApi, titles);

impl TitleApi<'_> {
    /// List titles.
    pub async fn index(&self) -> Result<TitleIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/title/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch title details by ID.
    pub async fn get(&self, id: u32) -> Result<Title, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(format!("/data/wow/title/{id}"), crate::Namespace::Static)
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use titles().index() instead. This method will be removed in v1.0.0.")]
    pub async fn get_title_index(&self) -> Result<TitleIndex, BlizzardAPIClientError> {
        self.titles().index().await
    }

    #[deprecated(note = "Use titles().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_title(&self, id: u32) -> Result<Title, BlizzardAPIClientError> {
        self.titles().get(id).await
    }
}
