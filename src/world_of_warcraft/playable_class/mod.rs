pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{
    PlayableClassIndexResponse, PlayableClassMediaResponse, PlayableClassResponse,
    PvpTalentSlotsResponse,
};
use super::WorldOfWarcraftClient;

resource!(PlayableClassApi, playable_classes);

impl PlayableClassApi<'_> {
    /// Read a class's power types, specializations and playable races.
    pub async fn get(
        &self,
        class_id: u32,
    ) -> Result<PlayableClassResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/playable-class/{class_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List playable classes.
    pub async fn index(&self) -> Result<PlayableClassIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/playable-class/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch the class icon assets.
    pub async fn media(
        &self,
        class_id: u32,
    ) -> Result<PlayableClassMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/playable-class/{class_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Read the class's PvP talent slots and unlock requirements.
    pub async fn pvp_talent_slots(
        &self,
        class_id: u32,
    ) -> Result<PvpTalentSlotsResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/playable-class/{class_id}/pvp-talent-slots"),
                crate::Namespace::Static,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use playable_classes().get() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_playable_class(
        &self,
        class_id: u32,
    ) -> Result<PlayableClassResponse, BlizzardAPIClientError> {
        self.playable_classes().get(class_id).await
    }

    #[deprecated(
        note = "Use playable_classes().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_playable_class_index(
        &self,
    ) -> Result<PlayableClassIndexResponse, BlizzardAPIClientError> {
        self.playable_classes().index().await
    }

    #[deprecated(
        note = "Use playable_classes().media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_playable_class_media(
        &self,
        class_id: u32,
    ) -> Result<PlayableClassMediaResponse, BlizzardAPIClientError> {
        self.playable_classes().media(class_id).await
    }

    #[deprecated(
        note = "Use playable_classes().pvp_talent_slots() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_pvp_talent_slots(
        &self,
        class_id: u32,
    ) -> Result<PvpTalentSlotsResponse, BlizzardAPIClientError> {
        self.playable_classes().pvp_talent_slots(class_id).await
    }
}
