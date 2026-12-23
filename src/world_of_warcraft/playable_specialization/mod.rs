pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};


use super::WorldOfWarcraftClient;

mod response;
pub use response::*;

resource!(PlayableSpecializationApi, playable_specializations, {
    get(spec_id: u32) -> PlayableSpecializationResponse => get_playable_specialization;
    index() -> PlayableSpecializationIndexResponse => get_playable_specialization_index;
    media(spec_id: u32) -> PlayableSpecializationMediaResponse => get_playable_specialization_media;
});

impl WorldOfWarcraftClient {
    pub async fn get_playable_specialization(
        &self,
        spec_id: u32,
    ) -> Result<PlayableSpecializationResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/playable-specialization/{spec_id}"),
                "static",
            )
            .await
    }
    pub async fn get_playable_specialization_index(
        &self,
    ) -> Result<PlayableSpecializationIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                "/data/wow/playable-specialization/index".to_string(),
                "static",
            )
            .await
    }
    pub async fn get_playable_specialization_media(
        &self,
        spec_id: u32,
    ) -> Result<PlayableSpecializationMediaResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/media/playable-specialization/{spec_id}"),
                "static",
            )
            .await
    }
}
