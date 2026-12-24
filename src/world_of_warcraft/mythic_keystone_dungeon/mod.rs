pub mod types;

use super::{
    WorldOfWarcraftClient,
    mythic_keystone_dungeon::types::{MythicKeystoneDungeon, MythicKeystoneDungeonIndex},
    mythic_keystone_dungeon::types::{
        MythicKeystoneIndex, MythicKeystonePeriod, MythicKeystonePeriodIndex, MythicKeystoneSeason,
        MythicKeystoneSeasonIndex,
    },
};
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(MythicKeystoneDungeonApi, mythic_keystone_dungeons);

impl MythicKeystoneDungeonApi<'_> {
    /// List Mythic Keystone dungeons.
    pub async fn index(&self) -> Result<MythicKeystoneDungeonIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/mythic-keystone/dungeon/index".to_string(),
                crate::Namespace::Dynamic,
            )
            .await
    }

    /// Read a dungeon's map and time limits by dungeon ID.
    pub async fn get(
        &self,
        dungeon_id: u32,
    ) -> Result<MythicKeystoneDungeon, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/mythic-keystone/dungeon/{dungeon_id}"),
                crate::Namespace::Dynamic,
            )
            .await
    }

    /// Discover links to Keystone seasons, periods and dungeons.
    pub async fn mythic_keystone_index(
        &self,
    ) -> Result<MythicKeystoneIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/mythic-keystone/index".to_string(),
                crate::Namespace::Dynamic,
            )
            .await
    }

    /// List Keystone periods including the current period.
    pub async fn mythic_keystone_period_index(
        &self,
    ) -> Result<MythicKeystonePeriodIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/mythic-keystone/period/index".to_string(),
                crate::Namespace::Dynamic,
            )
            .await
    }

    /// Fetch a Keystone period by period ID.
    pub async fn mythic_keystone_period(
        &self,
        period_id: u32,
    ) -> Result<MythicKeystonePeriod, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/mythic-keystone/period/{period_id}"),
                crate::Namespace::Dynamic,
            )
            .await
    }

    /// List seasons and identify the current Keystone season.
    pub async fn mythic_keystone_season_index(
        &self,
    ) -> Result<MythicKeystoneSeasonIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/mythic-keystone/season/index".to_string(),
                crate::Namespace::Dynamic,
            )
            .await
    }

    /// Read a season's periods and dates. An ongoing season may lack an end date.
    pub async fn mythic_keystone_season(
        &self,
        season_id: u32,
    ) -> Result<MythicKeystoneSeason, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/mythic-keystone/season/{season_id}"),
                crate::Namespace::Dynamic,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use mythic_keystone_dungeons().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_mythic_keystone_dungeon_index(
        &self,
    ) -> Result<MythicKeystoneDungeonIndex, BlizzardAPIClientError> {
        self.mythic_keystone_dungeons().index().await
    }

    #[deprecated(
        note = "Use mythic_keystone_dungeons().get() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_mythic_keystone_dungeon(
        &self,
        dungeon_id: u32,
    ) -> Result<MythicKeystoneDungeon, BlizzardAPIClientError> {
        self.mythic_keystone_dungeons().get(dungeon_id).await
    }

    #[deprecated(
        note = "Use mythic_keystone_dungeons().mythic_keystone_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_mythic_keystone_index(
        &self,
    ) -> Result<MythicKeystoneIndex, BlizzardAPIClientError> {
        self.mythic_keystone_dungeons()
            .mythic_keystone_index()
            .await
    }

    #[deprecated(
        note = "Use mythic_keystone_dungeons().mythic_keystone_period_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_mythic_keystone_period_index(
        &self,
    ) -> Result<MythicKeystonePeriodIndex, BlizzardAPIClientError> {
        self.mythic_keystone_dungeons()
            .mythic_keystone_period_index()
            .await
    }

    #[deprecated(
        note = "Use mythic_keystone_dungeons().mythic_keystone_period() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_mythic_keystone_period(
        &self,
        period_id: u32,
    ) -> Result<MythicKeystonePeriod, BlizzardAPIClientError> {
        self.mythic_keystone_dungeons()
            .mythic_keystone_period(period_id)
            .await
    }

    #[deprecated(
        note = "Use mythic_keystone_dungeons().mythic_keystone_season_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_mythic_keystone_season_index(
        &self,
    ) -> Result<MythicKeystoneSeasonIndex, BlizzardAPIClientError> {
        self.mythic_keystone_dungeons()
            .mythic_keystone_season_index()
            .await
    }

    #[deprecated(
        note = "Use mythic_keystone_dungeons().mythic_keystone_season() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_mythic_keystone_season(
        &self,
        season_id: u32,
    ) -> Result<MythicKeystoneSeason, BlizzardAPIClientError> {
        self.mythic_keystone_dungeons()
            .mythic_keystone_season(season_id)
            .await
    }
}
