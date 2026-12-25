//! WoW Forever resources. These undocumented routes may change independently of retail.
use crate::{BlizzardAPIClient, types::Href};

/// A Forever view sharing the application token, connection pool and quota.
#[derive(Clone)]
pub struct WorldOfWarcraftForeverClient {
    /// Shared Battle.net transport.
    pub client: BlizzardAPIClient,
}

impl BlizzardAPIClient {
    /// Access the ruleset-based WoW Forever API.
    pub fn world_of_warcraft_forever(&self) -> WorldOfWarcraftForeverClient {
        WorldOfWarcraftForeverClient {
            client: self.clone(),
        }
    }
}

impl WorldOfWarcraftForeverClient {
    /// Follow an API link on the configured regional origin.
    pub async fn get_href_data<T: serde::de::DeserializeOwned>(
        &self,
        href: &Href,
    ) -> crate::Result<T> {
        Ok(self.client.get_href_with_metadata(href.clone()).await?.data)
    }
}

const DYNAMIC_NAMESPACE: &str = "dynamic-forever";

pub mod auction_house;
pub mod ruleset;

impl WorldOfWarcraftForeverClient {
    async fn dynamic<T: serde::de::DeserializeOwned>(&self, path: String) -> crate::Result<T> {
        use crate::client::ApiRequestHelper;
        self.client
            .request_and_deserialize(path, DYNAMIC_NAMESPACE)
            .await
    }
}
