use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};
use serde::{Deserialize, Serialize};

use super::WorldOfWarcraftClient;

#[derive(Debug, Deserialize, Serialize)]
pub struct PlayableSpecializationResponse {
    pub key: Key,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PlayableSpecializationIndexResponse {
    pub character_specializations: Vec<SpecializationSummary>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PlayableSpecializationMediaResponse {
    pub assets: Vec<MediaAsset>,
    pub id: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Key {
    pub href: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SpecializationSummary {
    pub key: Key,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MediaAsset {
    #[serde(rename = "file_data_id")]
    pub file_data_id: u32,
    pub key: String,
    pub value: String,
}

resource!(PlayableSpecializationApi, playable_specializations);

impl PlayableSpecializationApi<'_> {
    pub async fn get(
        &self,
        spec_id: u32,
    ) -> Result<PlayableSpecializationResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/data/wow/playable-specialization/{spec_id}"),
                "static",
            )
            .await
    }
    pub async fn index(
        &self,
    ) -> Result<PlayableSpecializationIndexResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                "/data/wow/playable-specialization/index".to_string(),
                "static",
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
                "static",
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
