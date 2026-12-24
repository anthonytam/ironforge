pub mod types;

use self::types::WowTokenIndex;
use super::WorldOfWarcraftClient;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(WowTokenApi, wow_token);

impl WowTokenApi<'_> {
    /// Read the current regional WoW Token price and last update timestamp.
    pub async fn index(&self) -> Result<WowTokenIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/token/index".to_string(),
                crate::Namespace::Dynamic,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use wow_token().index() instead. This method will be removed in v1.0.0.")]
    pub async fn get_wow_token_index(&self) -> Result<WowTokenIndex, BlizzardAPIClientError> {
        self.wow_token().index().await
    }
}
