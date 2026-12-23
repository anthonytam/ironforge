pub mod types;

use self::types::{Heirloom, HeirloomIndex};
use super::WorldOfWarcraftClient;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(HeirloomApi, heirlooms);

impl HeirloomApi<'_> {
    pub async fn index(&self) -> Result<HeirloomIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/heirloom/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    pub async fn get(&self, id: u32) -> Result<Heirloom, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(format!("/data/wow/heirloom/{id}"), crate::Namespace::Static)
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use heirlooms().index() instead. This method will be removed in v1.0.0.")]
    pub async fn get_heirloom_index(&self) -> Result<HeirloomIndex, BlizzardAPIClientError> {
        self.heirlooms().index().await
    }

    #[deprecated(note = "Use heirlooms().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_heirloom(&self, id: u32) -> Result<Heirloom, BlizzardAPIClientError> {
        self.heirlooms().get(id).await
    }
}

#[cfg(test)]
mod tests;
