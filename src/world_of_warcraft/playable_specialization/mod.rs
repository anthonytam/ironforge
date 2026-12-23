pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};


use super::WorldOfWarcraftClient;

mod response;
pub use response::*;

resource!(PlayableSpecializationApi, playable_specializations);

impl PlayableSpecializationApi<'_> {
    pub async fn get(
        &self,
        spec_id: u32,
    ) -> Result<PlayableSpecializationResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/data/wow/playable-specialization/{spec_id}"),
                crate::Namespace::Static,
            )
            .await
    }
    pub async fn index(
        &self,
    ) -> Result<PlayableSpecializationIndexResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                "/data/wow/playable-specialization/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }
    pub async fn media(
        &self,
        spec_id: u32,
    ) -> Result<PlayableSpecializationMediaResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/data/wow/media/playable-specialization/{spec_id}"),
                crate::Namespace::Static,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use playable_specializations().get() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_playable_specialization(
        &self,
        spec_id: u32,
    ) -> Result<PlayableSpecializationResponse, BlizzardAPIClientError> {
        self.playable_specializations().get(spec_id).await
    }

    #[deprecated(
        note = "Use playable_specializations().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_playable_specialization_index(
        &self,
    ) -> Result<PlayableSpecializationIndexResponse, BlizzardAPIClientError> {
        self.playable_specializations().index().await
    }

    #[deprecated(
        note = "Use playable_specializations().media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_playable_specialization_media(
        &self,
        spec_id: u32,
    ) -> Result<PlayableSpecializationMediaResponse, BlizzardAPIClientError> {
        self.playable_specializations().media(spec_id).await
    }
}
