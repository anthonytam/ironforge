pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;

// Compatibility names for the former response module.
#[deprecated(note = "Use types::PlayableRaceResponse instead. Removed in v1.0.0.")]
pub type PlayableRaceResponse = types::PlayableRaceResponse;
#[deprecated(note = "Use types::PlayableRaceIndexResponse instead. Removed in v1.0.0.")]
pub type PlayableRaceIndexResponse = types::PlayableRaceIndexResponse;
#[deprecated(note = "Use world_of_warcraft::types::common::Href instead. Removed in v1.0.0.")]
pub type Key = super::types::common::Href;
#[deprecated(note = "Use types::PlayableRaceSummary instead. Removed in v1.0.0.")]
pub type RaceSummary = types::PlayableRaceSummary;

resource!(PlayableRaceApi, playable_races);

impl PlayableRaceApi<'_> {
    /// Fetch playable race details by ID.
    pub async fn get(
        &self,
        race_id: u32,
    ) -> Result<types::PlayableRaceResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/playable-race/{race_id}"),
                crate::Namespace::Static,
            )
            .await
    }
    /// List playable races.
    pub async fn index(&self) -> Result<types::PlayableRaceIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/playable-race/index".to_string(),
                crate::Namespace::Static,
            )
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
    ) -> Result<types::PlayableRaceResponse, BlizzardAPIClientError> {
        self.playable_races().get(race_id).await
    }

    #[deprecated(
        note = "Use playable_races().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_playable_race_index(
        &self,
    ) -> Result<types::PlayableRaceIndexResponse, BlizzardAPIClientError> {
        self.playable_races().index().await
    }
}
