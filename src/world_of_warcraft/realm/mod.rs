pub mod types;

use super::WorldOfWarcraftClient;
use self::types::{Realm, RealmIndex, RealmSearchParameters, RealmSearchResponse};
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(RealmApi, realms, {
    index() -> RealmIndex => get_realm_index;
    get(realm_slug: String) -> Realm => get_realm;
    search(params: &RealmSearchParameters) -> RealmSearchResponse => search_realm;
});

impl WorldOfWarcraftClient {
    pub async fn get_realm_index(&self) -> Result<RealmIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/realm/index".to_string(), "dynamic")
            .await
    }

    pub async fn get_realm(&self, realm_slug: String) -> Result<Realm, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/realm/{realm_slug}"), "dynamic")
            .await
    }

    pub async fn search_realm(
        &self,
        params: &RealmSearchParameters,
    ) -> Result<RealmSearchResponse, BlizzardAPIClientError> {
        let mut query = super::SearchQuery::new();
        if let Some(page) = params._page {
            query = query.page(page);
        }
        if let Some(order) = &params.orderby {
            query = query.order_by(order);
        }
        if let Some(value) = &params.timezone {
            query = query.field("timezone", value);
        }
        self.search("realm", "dynamic", &query).await
    }
}
