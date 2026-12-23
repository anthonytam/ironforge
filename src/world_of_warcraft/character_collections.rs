use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{
    WorldOfWarcraftClient,
    types::character_collections::{
        CharacterCollectionsIndexResponse, CharacterHeirloomsCollectionSummaryResponse,
        CharacterMountsCollectionSummaryResponse, CharacterPetsCollectionSummaryResponse,
        CharacterToysCollectionSummaryResponse, CharacterTransmogCollectionSummaryResponse,
    },
};

resource!(CharacterCollectionsApi, character_collections);

impl CharacterCollectionsApi<'_> {
    pub async fn index(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterCollectionsIndexResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/collections"
                ),
                "profile",
            )
            .await
    }

    pub async fn mounts_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterMountsCollectionSummaryResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/collections/mounts"
                ),
                "profile",
            )
            .await
    }

    pub async fn pets_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterPetsCollectionSummaryResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/collections/pets"
                ),
                "profile",
            )
            .await
    }

    pub async fn toys_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterToysCollectionSummaryResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/collections/toys"
                ),
                "profile",
            )
            .await
    }

    pub async fn heirlooms_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterHeirloomsCollectionSummaryResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/collections/heirlooms"
                ),
                "profile",
            )
            .await
    }

    pub async fn transmog_collection_summary(
        &self,
        realm_slug: &str,
        character_name: &str,
    ) -> Result<CharacterTransmogCollectionSummaryResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/profile/wow/character/{realm_slug}/{character_name}/collections/transmog"
                ),
                "profile",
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

#[cfg(test)]
mod character_collections_tests {
    use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

    #[tokio::test]
    async fn test_character_collections_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Character Collections Functions ===");
        
        let result = client.character_collections().index("zuljin", "panchäm").await;
        print_error(&result, "get_character_collections_index");
        
        let result = client.character_collections().mounts_collection_summary("zuljin", "panchäm").await;
        print_error(&result, "get_character_mounts_collection_summary");
        
        let result = client.character_collections().pets_collection_summary("zuljin", "panchäm").await;
        print_error(&result, "get_character_pets_collection_summary");

        let result = client.character_collections().toys_collection_summary("zuljin", "panchäm").await;
        print_error(&result, "get_character_toys_collection_summary");

        let result = client.character_collections().heirlooms_collection_summary("zuljin", "panchäm").await;
        print_error(&result, "get_character_heirlooms_collection_summary");

        let result = client.character_collections().transmog_collection_summary("zuljin", "panchäm").await;
        print_error(&result, "get_character_transmog_collection_summary");
    }
}