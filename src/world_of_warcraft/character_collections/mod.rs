pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{
    CharacterCollectionsIndexResponse, CharacterHeirloomsCollectionSummaryResponse,
    CharacterMountsCollectionSummaryResponse, CharacterPetsCollectionSummaryResponse,
    CharacterToysCollectionSummaryResponse, CharacterTransmogCollectionSummaryResponse,
};
use super::WorldOfWarcraftClient;

resource!(CharacterCollectionsApi, character_collections);

impl CharacterCollectionsApi<'_> {
    /// Discover links to this character's collection summaries.
    pub async fn index(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterCollectionsIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/collections"),
                crate::Namespace::Profile,
            )
            .await
    }

    /// List collected mounts and their favorite and usability flags.
    pub async fn mounts_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterMountsCollectionSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/collections/mounts"),
                crate::Namespace::Profile,
            )
            .await
    }

    /// Read the battle pet collection and unlocked slots.
    pub async fn pets_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterPetsCollectionSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/collections/pets"),
                crate::Namespace::Profile,
            )
            .await
    }

    /// List collected toys and favorite flags.
    pub async fn toys_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterToysCollectionSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/collections/toys"),
                crate::Namespace::Profile,
            )
            .await
    }

    /// List collected heirlooms and upgrade levels.
    pub async fn heirlooms_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterHeirloomsCollectionSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/collections/heirlooms"
                ),
                crate::Namespace::Profile,
            )
            .await
    }

    /// Read appearance sets and unlocked appearances by slot.
    pub async fn transmog_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterTransmogCollectionSummaryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/collections/transmogs"
                ),
                crate::Namespace::Profile,
            )
            .await
    }

    /// List the character's collected housing decor and quantities.
    pub async fn decor_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> crate::Result<types::CharacterDecorCollectionSummaryResponse> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/profile/wow/character/{realm_slug}/{character_name}/collections/decor"),
                crate::Namespace::Profile,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use character_collections().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_collections_index(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterCollectionsIndexResponse, BlizzardAPIClientError> {
        self.character_collections()
            .index(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_collections().mounts_collection_summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_mounts_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterMountsCollectionSummaryResponse, BlizzardAPIClientError> {
        self.character_collections()
            .mounts_collection_summary(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_collections().pets_collection_summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_pets_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterPetsCollectionSummaryResponse, BlizzardAPIClientError> {
        self.character_collections()
            .pets_collection_summary(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_collections().toys_collection_summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_toys_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterToysCollectionSummaryResponse, BlizzardAPIClientError> {
        self.character_collections()
            .toys_collection_summary(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_collections().heirlooms_collection_summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_heirlooms_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterHeirloomsCollectionSummaryResponse, BlizzardAPIClientError> {
        self.character_collections()
            .heirlooms_collection_summary(realm_slug, character_name)
            .await
    }

    #[deprecated(
        note = "Use character_collections().transmog_collection_summary() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_character_transmog_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterTransmogCollectionSummaryResponse, BlizzardAPIClientError> {
        self.character_collections()
            .transmog_collection_summary(realm_slug, character_name)
            .await
    }
}
