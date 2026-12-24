pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;

// Compatibility names for the former response module.
#[deprecated(note = "Use types::PlayableSpecializationResponse instead. Removed in v1.0.0.")]
pub type PlayableSpecializationResponse = types::PlayableSpecializationResponse;
#[deprecated(note = "Use types::PlayableSpecializationIndexResponse instead. Removed in v1.0.0.")]
pub type PlayableSpecializationIndexResponse = types::PlayableSpecializationIndexResponse;
#[deprecated(note = "Use types::PlayableSpecializationMediaResponse instead. Removed in v1.0.0.")]
pub type PlayableSpecializationMediaResponse = types::PlayableSpecializationMediaResponse;
#[deprecated(note = "Use world_of_warcraft::types::common::Href instead. Removed in v1.0.0.")]
pub type Key = super::types::common::Href;
#[deprecated(note = "Use types::PlayableSpecializationSummary instead. Removed in v1.0.0.")]
pub type SpecializationSummary = types::PlayableSpecializationSummary;
#[deprecated(note = "Use types::PlayableSpecializationMediaAsset instead. Removed in v1.0.0.")]
pub type MediaAsset = types::PlayableSpecializationMediaAsset;

resource!(PlayableSpecializationApi, playable_specializations);

impl PlayableSpecializationApi<'_> {
    /// Fetch a specialization's role, power type, talent trees and PvP talents.
    pub async fn get(
        &self,
        spec_id: u32,
    ) -> Result<types::PlayableSpecializationResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/playable-specialization/{spec_id}"),
                crate::Namespace::Static,
            )
            .await
    }
    /// List character and pet specializations separately.
    pub async fn index(
        &self,
    ) -> Result<types::PlayableSpecializationIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/playable-specialization/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }
    /// Fetch specialization icon assets.
    pub async fn media(
        &self,
        spec_id: u32,
    ) -> Result<types::PlayableSpecializationMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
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
    ) -> Result<types::PlayableSpecializationResponse, BlizzardAPIClientError> {
        self.playable_specializations().get(spec_id).await
    }

    #[deprecated(
        note = "Use playable_specializations().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_playable_specialization_index(
        &self,
    ) -> Result<types::PlayableSpecializationIndexResponse, BlizzardAPIClientError> {
        self.playable_specializations().index().await
    }

    #[deprecated(
        note = "Use playable_specializations().media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_playable_specialization_media(
        &self,
        spec_id: u32,
    ) -> Result<types::PlayableSpecializationMediaResponse, BlizzardAPIClientError> {
        self.playable_specializations().media(spec_id).await
    }
}
