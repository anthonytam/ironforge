pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};


use super::WorldOfWarcraftClient;

mod response;
pub use response::*;

resource!(PlayableRaceApi, playable_races, {
    get(race_id: u32) -> PlayableRaceResponse => get_playable_race;
    index() -> PlayableRaceIndexResponse => get_playable_race_index;
});

impl WorldOfWarcraftClient {
    pub async fn get_playable_race(
        &self,
        race_id: u32,
    ) -> Result<PlayableRaceResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/playable-race/{race_id}"), "static")
            .await
    }
    pub async fn get_playable_race_index(
        &self,
    ) -> Result<PlayableRaceIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/playable-race/index".to_string(), "static")
            .await
    }
}
