pub mod types;

use self::types::{ConnectedRealm, ConnectedRealmsIndex};
use super::WorldOfWarcraftClient;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(ConnectedRealmApi, connected_realms);

super::search::resource_search!(
    ConnectedRealmApi,
    "connected-realm",
    Dynamic,
    types::ConnectedRealmSearchParameters,
    types::ConnectedRealmSearchResponse,
    types::ConnectedRealmSearchResponseItem
);

impl ConnectedRealmApi<'_> {
    fn search_query(&self, params: &types::ConnectedRealmSearchParameters) -> crate::SearchQuery {
        let mut query = crate::SearchQuery::ordered(params._page, params.orderby.as_deref());
        if let Some(status) = &params.status_type {
            query = query.field("status.type", status);
        }
        if let Some(timezone) = &params.realms_timezone {
            query = query.field("realms.timezone", timezone);
        }
        query
    }

    /// List connected realm links. Follow a link with
    /// [WorldOfWarcraftClient::get_href_data] to discover its numeric ID.
    pub async fn index(&self) -> Result<ConnectedRealmsIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/connected-realm/index".to_string(),
                crate::Namespace::Dynamic,
            )
            .await
    }

    /// Fetch the member realms and population for a connected realm ID.
    pub async fn get(&self, id: u32) -> Result<ConnectedRealm, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/connected-realm/{id}"),
                crate::Namespace::Dynamic,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use connected_realms().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_connected_realms_index(
        &self,
    ) -> Result<ConnectedRealmsIndex, BlizzardAPIClientError> {
        self.connected_realms().index().await
    }

    #[deprecated(
        note = "Use connected_realms().get() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_connected_realm(
        &self,
        id: u32,
    ) -> Result<ConnectedRealm, BlizzardAPIClientError> {
        self.connected_realms().get(id).await
    }
}
