pub mod types;

use self::types::{
    MythicKeystoneAffix, MythicKeystoneAffixIndex, MythicKeystoneAffixMediaResponse,
};
use super::WorldOfWarcraftClient;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(MythicKeystoneAffixApi, mythic_keystone_affixes);

impl MythicKeystoneAffixApi<'_> {
    /// List Mythic Keystone affixes.
    pub async fn index(&self) -> Result<MythicKeystoneAffixIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/keystone-affix/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch Mythic Keystone affix details by ID.
    pub async fn get(&self, affix_id: u32) -> Result<MythicKeystoneAffix, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/keystone-affix/{affix_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch media assets for the specified Mythic Keystone affix ID.
    pub async fn media(
        &self,
        affix_id: u32,
    ) -> Result<MythicKeystoneAffixMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/keystone-affix/{affix_id}"),
                crate::Namespace::Static,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use mythic_keystone_affixes().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_mythic_keystone_affix_index(
        &self,
    ) -> Result<MythicKeystoneAffixIndex, BlizzardAPIClientError> {
        self.mythic_keystone_affixes().index().await
    }

    #[deprecated(
        note = "Use mythic_keystone_affixes().get() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_mythic_keystone_affix(
        &self,
        affix_id: u32,
    ) -> Result<MythicKeystoneAffix, BlizzardAPIClientError> {
        self.mythic_keystone_affixes().get(affix_id).await
    }

    #[deprecated(
        note = "Use mythic_keystone_affixes().media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_mythic_keystone_affix_media(
        &self,
        affix_id: u32,
    ) -> Result<MythicKeystoneAffixMediaResponse, BlizzardAPIClientError> {
        self.mythic_keystone_affixes().media(affix_id).await
    }
}
