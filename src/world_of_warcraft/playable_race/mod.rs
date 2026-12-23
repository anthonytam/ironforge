pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};


use super::WorldOfWarcraftClient;

mod response;
pub use response::*;

resource!(PlayableRaceApi, playable_races);

impl PlayableRaceApi<'_> {
    pub async fn get(
        &self,
        race_id: u32,
    ) -> Result<PlayableRaceResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(format!("/data/wow/playable-race/{race_id}"), crate::Namespace::Static)
            .await
    }
    pub async fn index(
        &self,
    ) -> Result<PlayableRaceIndexResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize("/data/wow/playable-race/index".to_string(), crate::Namespace::Static)
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use playable_races().get() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_playable_race(
        &self,
        race_id: u32,
    ) -> Result<PlayableRaceResponse, BlizzardAPIClientError> {
        self.playable_races().get(race_id).await
    }

    #[deprecated(
        note = "Use playable_races().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_playable_race_index(
        &self,
    ) -> Result<PlayableRaceIndexResponse, BlizzardAPIClientError> {
        self.playable_races().index().await
    }
}
