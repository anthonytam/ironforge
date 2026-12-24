pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{
    PvpLeaderboardIndexResponse, PvpLeaderboardResponse, PvpRewardsIndexResponse,
    PvpSeasonIndexResponse, PvpSeasonResponse,
};
use super::WorldOfWarcraftClient;

resource!(PvpSeasonApi, pvp_seasons);

impl PvpSeasonApi<'_> {
    /// Read the season's dates and links to rankings and rewards.
    pub async fn get(
        &self,
        pvp_season_id: u32,
    ) -> Result<PvpSeasonResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/pvp-season/{pvp_season_id}"),
                crate::Namespace::Dynamic,
            )
            .await
    }

    /// List PvP seasons and the current season reference.
    pub async fn index(&self) -> Result<PvpSeasonIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/pvp-season/index".to_string(),
                crate::Namespace::Dynamic,
            )
            .await
    }

    /// Read ranked characters for a season and bracket slug.
    pub async fn pvp_leaderboard(
        &self,
        pvp_season_id: u32,
        bracket: &str,
    ) -> Result<PvpLeaderboardResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/pvp-season/{pvp_season_id}/pvp-leaderboard/{bracket}"),
                crate::Namespace::Dynamic,
            )
            .await
    }

    /// Discover leaderboard links for a season. Some brackets have no numeric ID.
    pub async fn pvp_leaderboard_index(
        &self,
        pvp_season_id: u32,
    ) -> Result<PvpLeaderboardIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/pvp-season/{pvp_season_id}/pvp-leaderboard/index"),
                crate::Namespace::Dynamic,
            )
            .await
    }

    /// List available rewards for a PvP season.
    pub async fn pvp_rewards_index(
        &self,
        pvp_season_id: u32,
    ) -> Result<PvpRewardsIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/pvp-season/{pvp_season_id}/pvp-reward/index"),
                crate::Namespace::Dynamic,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use pvp_seasons().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_pvp_season(
        &self,
        pvp_season_id: u32,
    ) -> Result<PvpSeasonResponse, BlizzardAPIClientError> {
        self.pvp_seasons().get(pvp_season_id).await
    }

    #[deprecated(
        note = "Use pvp_seasons().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_pvp_season_index(
        &self,
    ) -> Result<PvpSeasonIndexResponse, BlizzardAPIClientError> {
        self.pvp_seasons().index().await
    }

    #[deprecated(
        note = "Use pvp_seasons().pvp_leaderboard() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_pvp_leaderboard(
        &self,
        pvp_season_id: u32,
        bracket: &str,
    ) -> Result<PvpLeaderboardResponse, BlizzardAPIClientError> {
        self.pvp_seasons()
            .pvp_leaderboard(pvp_season_id, bracket)
            .await
    }

    #[deprecated(
        note = "Use pvp_seasons().pvp_leaderboard_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_pvp_leaderboard_index(
        &self,
        pvp_season_id: u32,
    ) -> Result<PvpLeaderboardIndexResponse, BlizzardAPIClientError> {
        self.pvp_seasons()
            .pvp_leaderboard_index(pvp_season_id)
            .await
    }

    #[deprecated(
        note = "Use pvp_seasons().pvp_rewards_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_pvp_rewards_index(
        &self,
        pvp_season_id: u32,
    ) -> Result<PvpRewardsIndexResponse, BlizzardAPIClientError> {
        self.pvp_seasons().pvp_rewards_index(pvp_season_id).await
    }
}
