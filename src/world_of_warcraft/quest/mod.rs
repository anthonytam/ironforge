pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{
    QuestAreaIndexResponse, QuestAreaResponse, QuestCategoryIndexResponse, QuestCategoryResponse,
    QuestIndexResponse, QuestResponse, QuestTypeIndexResponse, QuestTypeResponse,
};
use super::WorldOfWarcraftClient;

resource!(QuestApi, quests);

impl QuestApi<'_> {
    /// Fetch a quest's requirements and rewards.
    pub async fn get(&self, quest_id: u32) -> Result<QuestResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/quest/{quest_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Discover quest area, category and type indexes.
    pub async fn index(&self) -> Result<QuestIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/quest/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch a quest area by ID.
    pub async fn area(
        &self,
        quest_area_id: u32,
    ) -> Result<QuestAreaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/quest/area/{quest_area_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List quest areas.
    pub async fn area_index(&self) -> Result<QuestAreaIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/quest/area/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch a quest category by ID.
    pub async fn category(
        &self,
        quest_category_id: u32,
    ) -> Result<QuestCategoryResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/quest/category/{quest_category_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List quest categories.
    pub async fn category_index(
        &self,
    ) -> Result<QuestCategoryIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/quest/category/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch a quest type by ID.
    pub async fn quest_type(
        &self,
        quest_type_id: u32,
    ) -> Result<QuestTypeResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/quest/type/{quest_type_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List quest types.
    pub async fn type_index(&self) -> Result<QuestTypeIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/quest/type/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use quests().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_quest(&self, quest_id: u32) -> Result<QuestResponse, BlizzardAPIClientError> {
        self.quests().get(quest_id).await
    }

    #[deprecated(note = "Use quests().index() instead. This method will be removed in v1.0.0.")]
    pub async fn get_quest_index(&self) -> Result<QuestIndexResponse, BlizzardAPIClientError> {
        self.quests().index().await
    }

    #[deprecated(note = "Use quests().area() instead. This method will be removed in v1.0.0.")]
    pub async fn get_quest_area(
        &self,
        quest_area_id: u32,
    ) -> Result<QuestAreaResponse, BlizzardAPIClientError> {
        self.quests().area(quest_area_id).await
    }

    #[deprecated(
        note = "Use quests().area_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_quest_area_index(
        &self,
    ) -> Result<QuestAreaIndexResponse, BlizzardAPIClientError> {
        self.quests().area_index().await
    }

    #[deprecated(note = "Use quests().category() instead. This method will be removed in v1.0.0.")]
    pub async fn get_quest_category(
        &self,
        quest_category_id: u32,
    ) -> Result<QuestCategoryResponse, BlizzardAPIClientError> {
        self.quests().category(quest_category_id).await
    }

    #[deprecated(
        note = "Use quests().category_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_quest_category_index(
        &self,
    ) -> Result<QuestCategoryIndexResponse, BlizzardAPIClientError> {
        self.quests().category_index().await
    }

    #[deprecated(
        note = "Use quests().quest_type() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_quest_type(
        &self,
        quest_type_id: u32,
    ) -> Result<QuestTypeResponse, BlizzardAPIClientError> {
        self.quests().quest_type(quest_type_id).await
    }

    #[deprecated(
        note = "Use quests().type_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_quest_type_index(
        &self,
    ) -> Result<QuestTypeIndexResponse, BlizzardAPIClientError> {
        self.quests().type_index().await
    }
}
