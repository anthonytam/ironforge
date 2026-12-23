pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::WorldOfWarcraftClient;
use self::types::{
        QuestAreaIndexResponse, QuestAreaResponse, QuestCategoryIndexResponse,
        QuestCategoryResponse, QuestIndexResponse, QuestResponse, QuestTypeIndexResponse,
        QuestTypeResponse,
    };

resource!(QuestApi, quests, {
    get(quest_id: u32) -> QuestResponse => get_quest;
    index() -> QuestIndexResponse => get_quest_index;
    area(quest_area_id: u32) -> QuestAreaResponse => get_quest_area;
    area_index() -> QuestAreaIndexResponse => get_quest_area_index;
    category(quest_category_id: u32) -> QuestCategoryResponse => get_quest_category;
    category_index() -> QuestCategoryIndexResponse => get_quest_category_index;
    quest_type(quest_type_id: u32) -> QuestTypeResponse => get_quest_type;
    type_index() -> QuestTypeIndexResponse => get_quest_type_index;
});

impl WorldOfWarcraftClient {
    pub async fn get_quest(&self, quest_id: u32) -> Result<QuestResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/quest/{quest_id}"), "static")
            .await
    }

    pub async fn get_quest_index(&self) -> Result<QuestIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/quest/index".to_string(), "static")
            .await
    }

    pub async fn get_quest_area(
        &self,
        quest_area_id: u32,
    ) -> Result<QuestAreaResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/quest-area/{quest_area_id}"), "static")
            .await
    }

    pub async fn get_quest_area_index(
        &self,
    ) -> Result<QuestAreaIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/quest-area/index".to_string(), "static")
            .await
    }

    pub async fn get_quest_category(
        &self,
        quest_category_id: u32,
    ) -> Result<QuestCategoryResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/quest-category/{quest_category_id}"),
                "static",
            )
            .await
    }

    pub async fn get_quest_category_index(
        &self,
    ) -> Result<QuestCategoryIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/quest-category/index".to_string(), "static")
            .await
    }

    pub async fn get_quest_type(
        &self,
        quest_type_id: u32,
    ) -> Result<QuestTypeResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/quest-type/{quest_type_id}"), "static")
            .await
    }

    pub async fn get_quest_type_index(
        &self,
    ) -> Result<QuestTypeIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/quest-type/index".to_string(), "static")
            .await
    }
}
