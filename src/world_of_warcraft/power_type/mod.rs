pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{PowerTypeIndexResponse, PowerTypeResponse};
use super::WorldOfWarcraftClient;

resource!(PowerTypeApi, power_types);

impl PowerTypeApi<'_> {
    /// Fetch power type details by ID.
    pub async fn get(
        &self,
        power_type_id: u32,
    ) -> Result<PowerTypeResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/power-type/{power_type_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List power types.
    pub async fn index(&self) -> Result<PowerTypeIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/power-type/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use power_types().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_power_type(
        &self,
        power_type_id: u32,
    ) -> Result<PowerTypeResponse, BlizzardAPIClientError> {
        self.power_types().get(power_type_id).await
    }

    #[deprecated(
        note = "Use power_types().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_power_type_index(
        &self,
    ) -> Result<PowerTypeIndexResponse, BlizzardAPIClientError> {
        self.power_types().index().await
    }
}
