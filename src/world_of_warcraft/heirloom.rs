use super::{
    WorldOfWarcraftClient,
    types::heirloom::{Heirloom, HeirloomIndex},
};
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(HeirloomApi, heirlooms);

impl HeirloomApi<'_> {
    pub async fn index(&self) -> Result<HeirloomIndex, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize("/data/wow/heirloom/index".to_string(), "static")
            .await
    }

    pub async fn get(&self, id: u32) -> Result<Heirloom, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(format!("/data/wow/heirloom/{id}"), "static")
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use heirlooms().index() instead. This method will be removed in v1.0.0.")]
    pub async fn get_heirloom_index(&self) -> Result<HeirloomIndex, BlizzardAPIClientError> {
        self.heirlooms().index().await
    }

    #[deprecated(note = "Use heirlooms().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_heirloom(&self, id: u32) -> Result<Heirloom, BlizzardAPIClientError> {
        self.heirlooms().get(id).await
    }
}

#[cfg(test)]
mod heirloom_tests {
    use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

    #[tokio::test]
    async fn test_heirloom_functions() {
        let client = create_test_client().await;
        
        println!("\n=== Testing Heirloom Functions ===");
        
        let heirloom_index = client.heirlooms().index().await;
        print_error(&heirloom_index, "get_heirloom_index");
        
        let heirloom_index = heirloom_index.unwrap();
        let heirloom = heirloom_index.heirlooms.first().unwrap();
        let result = client.heirlooms().get(heirloom.id).await;
        print_error(&result, "get_heirloom");
    }
}   