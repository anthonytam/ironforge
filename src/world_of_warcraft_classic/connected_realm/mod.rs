//! Discover connected realms for the selected Classic edition.
pub mod types;
use self::types::{ConnectedRealm, ConnectedRealmsIndex};

crate::wow_common::resource!(
    super::WorldOfWarcraftClassicClient,
    ConnectedRealmApi,
    connected_realms
);

impl ConnectedRealmApi<'_> {
    /// List connected realm links. Follow each desired link with the Classic client's
    /// `get_href_data::<ConnectedRealm>` to discover the connected realm ID.
    pub async fn index(&self) -> crate::Result<ConnectedRealmsIndex> {
        self.wow
            .dynamic("/data/wow/connected-realm/index".into())
            .await
    }

    /// Fetch a connected realm and its member realms by connected realm ID.
    pub async fn get(&self, connected_realm_id: u32) -> crate::Result<ConnectedRealm> {
        self.wow
            .dynamic(format!("/data/wow/connected-realm/{connected_realm_id}"))
            .await
    }
}
