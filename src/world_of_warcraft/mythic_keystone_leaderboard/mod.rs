pub mod types;

use self::types::{MythicKeystoneLeaderboard, MythicKeystoneLeaderboardIndex};
use super::WorldOfWarcraftClient;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(MythicKeystoneLeaderboardApi, mythic_keystone_leaderboards);

impl MythicKeystoneLeaderboardApi<'_> {
    /// Discover dungeon leaderboards for a connected realm.
    pub async fn index(
        &self,
        connected_realm_id: u32,
    ) -> Result<MythicKeystoneLeaderboardIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/connected-realm/{connected_realm_id}/mythic-leaderboard/index"),
                crate::Namespace::Dynamic,
            )
            .await
    }

    /// Fetch ranked runs for one connected realm, dungeon and Keystone period.
    pub async fn get(
        &self,
        connected_realm_id: u32,
        dungeon_id: u32,
        period: u32,
    ) -> Result<MythicKeystoneLeaderboard, BlizzardAPIClientError> {
        self.wow.client
            .request_and_deserialize(
                format!(
                    "/data/wow/connected-realm/{connected_realm_id}/mythic-leaderboard/{dungeon_id}/period/{period}"
                ),
                crate::Namespace::Dynamic,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use mythic_keystone_leaderboards().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_mythic_keystone_leaderboard_index(
        &self,
        connected_realm_id: u32,
    ) -> Result<MythicKeystoneLeaderboardIndex, BlizzardAPIClientError> {
        self.mythic_keystone_leaderboards()
            .index(connected_realm_id)
            .await
    }

    #[deprecated(
        note = "Use mythic_keystone_leaderboards().get() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_mythic_keystone_leaderboard(
        &self,
        connected_realm_id: u32,
        dungeon_id: u32,
        period: u32,
    ) -> Result<MythicKeystoneLeaderboard, BlizzardAPIClientError> {
        self.mythic_keystone_leaderboards()
            .get(connected_realm_id, dungeon_id, period)
            .await
    }
}
