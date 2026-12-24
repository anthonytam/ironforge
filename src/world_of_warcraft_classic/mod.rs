//! Classic progression and Era resources. Enable `wow-classic` for both.
use crate::{BlizzardAPIClient, types::Href};

/// Blizzard uses separate namespaces for progression and Era realms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassicVersion {
    Progression,
    Era,
}

/// A Classic view sharing the application token, connection pool and quota.
#[derive(Clone)]
pub struct WorldOfWarcraftClassicClient {
    /// Shared Battle.net transport.
    pub client: BlizzardAPIClient,
    version: ClassicVersion,
}

impl BlizzardAPIClient {
    /// Access progression Classic realms.
    pub fn world_of_warcraft_classic(&self) -> WorldOfWarcraftClassicClient {
        WorldOfWarcraftClassicClient {
            client: self.clone(),
            version: ClassicVersion::Progression,
        }
    }

    /// Access Classic Era realms.
    pub fn world_of_warcraft_classic_era(&self) -> WorldOfWarcraftClassicClient {
        WorldOfWarcraftClassicClient {
            client: self.clone(),
            version: ClassicVersion::Era,
        }
    }
}

impl WorldOfWarcraftClassicClient {
    /// Identify the realm family this view addresses.
    pub fn version(&self) -> ClassicVersion {
        self.version
    }

    /// Follow an API link on the configured regional origin.
    pub async fn get_href_data<T: serde::de::DeserializeOwned>(
        &self,
        href: &Href,
    ) -> crate::Result<T> {
        Ok(self.client.get_href_with_metadata(href.clone()).await?.data)
    }
}

pub mod auction_house;
pub mod connected_realm;

impl WorldOfWarcraftClassicClient {
    async fn dynamic<T: serde::de::DeserializeOwned>(&self, path: String) -> crate::Result<T> {
        use crate::client::ApiRequestHelper;
        let namespace = match self.version {
            ClassicVersion::Progression => "dynamic-classic",
            ClassicVersion::Era => "dynamic-classic1x",
        };
        self.client.request_and_deserialize(path, namespace).await
    }
}
