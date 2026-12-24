//! Dynamic neighborhood maps and individual neighborhoods.
pub mod types;

use super::WorldOfWarcraftClient;
use crate::{Namespace, api_client::ApiRequestHelper};
use types::{Neighborhood, NeighborhoodMap, NeighborhoodMapIndex};

resource!(NeighborhoodApi, neighborhoods);

impl NeighborhoodApi<'_> {
    /// List the neighborhood maps available in this region.
    pub async fn map_index(&self) -> crate::Result<NeighborhoodMapIndex> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/neighborhood-map/index".into(),
                Namespace::Dynamic,
            )
            .await
    }

    /// Fetch a neighborhood map by ID.
    pub async fn map(&self, map_id: u32) -> crate::Result<NeighborhoodMap> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/neighborhood-map/{map_id}"),
                Namespace::Dynamic,
            )
            .await
    }

    /// Look up a neighborhood within its map.
    pub async fn get(&self, map_id: u32, neighborhood_id: u64) -> crate::Result<Neighborhood> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/neighborhood-map/{map_id}/neighborhood/{neighborhood_id}"),
                Namespace::Dynamic,
            )
            .await
    }
}
