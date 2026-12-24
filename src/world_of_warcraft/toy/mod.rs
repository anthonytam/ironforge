pub mod types;

use self::types::{Toy, ToyIndex};
use super::WorldOfWarcraftClient;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(ToyApi, toys);

impl ToyApi<'_> {
    /// List toys.
    pub async fn index(&self) -> Result<ToyIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize("/data/wow/toy/index".to_string(), crate::Namespace::Static)
            .await
    }

    /// Fetch toy details by ID.
    pub async fn get(&self, id: u32) -> Result<Toy, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(format!("/data/wow/toy/{id}"), crate::Namespace::Static)
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use toys().index() instead. This method will be removed in v1.0.0.")]
    pub async fn get_toy_index(&self) -> Result<ToyIndex, BlizzardAPIClientError> {
        self.toys().index().await
    }

    #[deprecated(note = "Use toys().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_toy(&self, id: u32) -> Result<Toy, BlizzardAPIClientError> {
        self.toys().get(id).await
    }
}
