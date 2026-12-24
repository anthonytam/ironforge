pub mod types;

use self::types::MythicRaidLeaderboard;
use super::WorldOfWarcraftClient;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(MythicRaidLeaderboardApi, mythic_raid_leaderboards);

impl MythicRaidLeaderboardApi<'_> {
    /// Read the Mythic Hall of Fame for a raid slug and faction.
    pub async fn get(
        &self,
        raid_name: &str,
        faction: &str,
    ) -> Result<MythicRaidLeaderboard, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/leaderboard/hall-of-fame/{raid_name}/{faction}"),
                crate::Namespace::Dynamic,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use mythic_raid_leaderboards().get() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_mythic_raid_leaderboard(
        &self,
        raid_name: &str,
        faction: &str,
    ) -> Result<MythicRaidLeaderboard, BlizzardAPIClientError> {
        self.mythic_raid_leaderboards()
            .get(raid_name, faction)
            .await
    }
}
