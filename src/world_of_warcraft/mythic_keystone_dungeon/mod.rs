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

resource!(MythicKeystoneDungeonApi, mythic_keystone_dungeons, {
    index() -> MythicKeystoneDungeonIndex => get_mythic_keystone_dungeon_index;
    get(dungeon_id: u32) -> MythicKeystoneDungeon => get_mythic_keystone_dungeon;
    mythic_keystone_index() -> MythicKeystoneIndex => get_mythic_keystone_index;
    mythic_keystone_period_index() -> MythicKeystonePeriodIndex => get_mythic_keystone_period_index;
    mythic_keystone_period(period_id: u32) -> MythicKeystonePeriod => get_mythic_keystone_period;
    mythic_keystone_season_index() -> MythicKeystoneSeasonIndex => get_mythic_keystone_season_index;
    mythic_keystone_season(season_id: u32) -> MythicKeystoneSeason => get_mythic_keystone_season;
});

impl WorldOfWarcraftClient {
    pub async fn get_mythic_keystone_dungeon_index(
        &self,
    ) -> Result<MythicKeystoneDungeonIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                "/data/wow/mythic-keystone/dungeon/index".to_string(),
                "static",
            )
            .await
    }

    pub async fn get_mythic_keystone_dungeon(
        &self,
        dungeon_id: u32,
    ) -> Result<MythicKeystoneDungeon, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/mythic-keystone/dungeon/{dungeon_id}"),
                "static",
            )
            .await
    }

    pub async fn get_mythic_keystone_index(
        &self,
    ) -> Result<MythicKeystoneIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/mythic-keystone/index".to_string(), "static")
            .await
    }

    pub async fn get_mythic_keystone_period_index(
        &self,
    ) -> Result<MythicKeystonePeriodIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                "/data/wow/mythic-keystone/period/index".to_string(),
                "static",
            )
            .await
    }

    pub async fn get_mythic_keystone_period(
        &self,
        period_id: u32,
    ) -> Result<MythicKeystonePeriod, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/mythic-keystone/period/{period_id}"),
                "static",
            )
            .await
    }

    pub async fn get_mythic_keystone_season_index(
        &self,
    ) -> Result<MythicKeystoneSeasonIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                "/data/wow/mythic-keystone/season/index".to_string(),
                "static",
            )
            .await
    }

    pub async fn get_mythic_keystone_season(
        &self,
        season_id: u32,
    ) -> Result<MythicKeystoneSeason, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/mythic-keystone/season/{season_id}"),
                "static",
            )
            .await
    }
}
