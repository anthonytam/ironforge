pub mod types;

use super::WorldOfWarcraftClient;
use self::types::{Toy, ToyIndex};
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(ToyApi, toys, {
    index() -> ToyIndex => get_toy_index;
    get(id: u32) -> Toy => get_toy;
});

impl WorldOfWarcraftClient {
    pub async fn get_toy_index(&self) -> Result<ToyIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/toy/index".to_string(), "static")
            .await
    }

    pub async fn get_toy(&self, id: u32) -> Result<Toy, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/toy/{id}"), "static")
            .await
    }
}
