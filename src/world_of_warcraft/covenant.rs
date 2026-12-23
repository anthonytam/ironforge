use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{WorldOfWarcraftClient, types::covenant::*};

resource!(CovenantApi, covenants);

impl CovenantApi<'_> {
    pub async fn conduit(
        &self,
        conduit_id: u32,
    ) -> Result<ConduitResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/data/wow/covenant/conduit/{conduit_id}"),
                "static",
            )
            .await
    }

    pub async fn conduit_index(&self) -> Result<ConduitIndexResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize("/data/wow/covenant/conduit/index".to_string(), "static")
            .await
    }

    pub async fn get(
        &self,
        covenant_id: u32,
    ) -> Result<CovenantResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(format!("/data/wow/covenant/{covenant_id}"), "static")
            .await
    }

    pub async fn index(&self) -> Result<CovenantIndexResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize("/data/wow/covenant/index".to_string(), "static")
            .await
    }

    pub async fn media(
        &self,
        covenant_id: u32,
    ) -> Result<CovenantMediaResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/data/wow/media/covenant/{covenant_id}"),
                "static",
            )
            .await
    }

    pub async fn soulbind(
        &self,
        soulbind_id: u32,
    ) -> Result<SoulbindResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!("/data/wow/covenant/soulbind/{soulbind_id}"),
                "static",
            )
            .await
    }

    pub async fn soulbind_index(&self) -> Result<SoulbindIndexResponse, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize("/data/wow/covenant/soulbind/index".to_string(), "static")
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use covenants().conduit() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_conduit(
        &self,
        conduit_id: u32,
    ) -> Result<ConduitResponse, BlizzardAPIClientError> {
        self.covenants().conduit(conduit_id).await
    }

    #[deprecated(
        note = "Use covenants().conduit_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_conduit_index(&self) -> Result<ConduitIndexResponse, BlizzardAPIClientError> {
        self.covenants().conduit_index().await
    }

    #[deprecated(note = "Use covenants().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_covenant(
        &self,
        covenant_id: u32,
    ) -> Result<CovenantResponse, BlizzardAPIClientError> {
        self.covenants().get(covenant_id).await
    }

    #[deprecated(note = "Use covenants().index() instead. This method will be removed in v1.0.0.")]
    pub async fn get_covenant_index(
        &self,
    ) -> Result<CovenantIndexResponse, BlizzardAPIClientError> {
        self.covenants().index().await
    }

    #[deprecated(note = "Use covenants().media() instead. This method will be removed in v1.0.0.")]
    pub async fn get_covenant_media(
        &self,
        covenant_id: u32,
    ) -> Result<CovenantMediaResponse, BlizzardAPIClientError> {
        self.covenants().media(covenant_id).await
    }

    #[deprecated(
        note = "Use covenants().soulbind() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_soulbind(
        &self,
        soulbind_id: u32,
    ) -> Result<SoulbindResponse, BlizzardAPIClientError> {
        self.covenants().soulbind(soulbind_id).await
    }

    #[deprecated(
        note = "Use covenants().soulbind_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_soulbind_index(
        &self,
    ) -> Result<SoulbindIndexResponse, BlizzardAPIClientError> {
        self.covenants().soulbind_index().await
    }
}

#[cfg(test)]
mod covenant_tests {
    use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

    #[tokio::test]
    async fn test_covenant_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Covenant Functions ===");
        
        let covenant_index = client.covenants().index().await;
        print_error(&covenant_index, "get_covenants_index");
        
        let covenant_index = covenant_index.unwrap();
        let covenant = covenant_index.covenants.first().unwrap();
        let result = client.covenants().get(covenant.id).await;
        print_error(&result, "get_covenant");
        
        let result = client.covenants().media(covenant.id).await;
        print_error(&result, "get_covenant_media");
        
        let soulbind_index = client.covenants().soulbind_index().await;
        print_error(&soulbind_index, "get_soulbinds_index");
        
        let soulbind_index = soulbind_index.unwrap();
        let soulbind = soulbind_index.soulbinds.first().unwrap();
        let result = client.covenants().soulbind(soulbind.id).await;
        print_error(&result, "get_soulbind");
        
        let conduit_index = client.covenants().conduit_index().await;
        print_error(&conduit_index, "get_conduits_index");
        
        let conduit_index = conduit_index.unwrap();
        let conduit = conduit_index.conduits.first().unwrap();
        let result = client.covenants().conduit(conduit.id).await;
        print_error(&result, "get_conduit");
    }
}