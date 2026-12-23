pub mod types;

use super::WorldOfWarcraftClient;
use self::types::WowTokenIndex;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(WowTokenApi, wow_token, {
    index() -> WowTokenIndex => get_wow_token_index;
});

impl WorldOfWarcraftClient {
    pub async fn get_wow_token_index(&self) -> Result<WowTokenIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/token/index".to_string(), "dynamic")
            .await
    }
}
