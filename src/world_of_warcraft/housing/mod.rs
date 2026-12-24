//! Retail housing catalog. Use `decor()`, `fixtures()`, `fixture_hooks()` and
//! `rooms()` on the WoW client to browse the static catalogs.
pub mod types;

use super::WorldOfWarcraftClient;
use crate::{Namespace, SearchQuery, api_client::ApiRequestHelper};
use types::*;

// The four catalogs share the same URL layout but have different wire types.
macro_rules! catalog {
    ($api:ident, $accessor:ident, $document:literal, $index:ty, $detail:ty) => {
        resource!($api, $accessor);
        impl $api<'_> {
            /// List named entries in this catalog.
            pub async fn index(&self) -> crate::Result<$index> {
                self.wow
                    .client
                    .request_and_deserialize(
                        concat!("/data/wow/", $document, "/index").into(),
                        Namespace::Static,
                    )
                    .await
            }

            /// Fetch a catalog entry by its numeric ID.
            pub async fn get(&self, id: u32) -> crate::Result<$detail> {
                self.wow
                    .client
                    .request_and_deserialize(
                        format!(concat!("/data/wow/", $document, "/{}"), id),
                        Namespace::Static,
                    )
                    .await
            }
        }
    };
}

catalog!(DecorApi, decor, "decor", DecorIndex, Decor);
catalog!(FixtureApi, fixtures, "fixture", FixtureIndex, Fixture);
catalog!(
    FixtureHookApi,
    fixture_hooks,
    "fixture-hook",
    FixtureHookIndex,
    FixtureHook
);
catalog!(RoomApi, rooms, "room", RoomIndex, Room);

super::search::resource_search!(
    DecorApi,
    "decor",
    Static,
    DecorSearchParameters,
    DecorSearchResponse,
    DecorSearchResponseItem
);
super::search::resource_search!(
    FixtureApi,
    "fixture",
    Static,
    FixtureSearchParameters,
    FixtureSearchResponse,
    FixtureSearchResponseItem
);
super::search::resource_search!(
    FixtureHookApi,
    "fixture-hook",
    Static,
    FixtureHookSearchParameters,
    FixtureHookSearchResponse,
    FixtureHookSearchResponseItem
);
super::search::resource_search!(
    RoomApi,
    "room",
    Static,
    RoomSearchParameters,
    RoomSearchResponse,
    RoomSearchResponseItem
);

impl NamedHousingSearchParameters {
    fn query(&self, locale: crate::Locale) -> SearchQuery {
        SearchQuery::ordered(self._page, self.orderby.as_deref()).localized(
            "name",
            self.name.as_deref(),
            self.locale.as_deref(),
            locale,
        )
    }
}

impl DecorApi<'_> {
    fn search_query(&self, params: &DecorSearchParameters) -> SearchQuery {
        params.query(self.wow.client.locale())
    }
}
impl FixtureApi<'_> {
    fn search_query(&self, params: &FixtureSearchParameters) -> SearchQuery {
        params.query(self.wow.client.locale())
    }
}
impl RoomApi<'_> {
    fn search_query(&self, params: &RoomSearchParameters) -> SearchQuery {
        params.query(self.wow.client.locale())
    }
}
impl FixtureHookApi<'_> {
    fn search_query(&self, params: &FixtureHookSearchParameters) -> SearchQuery {
        SearchQuery::ordered(params._page, params.orderby.as_deref())
    }
}
