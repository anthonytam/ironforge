pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use self::types::{
    Achievement, AchievementCategoryIndex, AchievementMedia, AchievementSummaryCategory,
    AchievementsIndex,
};
use super::WorldOfWarcraftClient;

resource!(AchievementsApi, achievements);

impl AchievementsApi<'_> {
    /// List achievement categories, including roots and guild categories.
    pub async fn categories_index(
        &self,
    ) -> Result<AchievementCategoryIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/achievement-category/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch a category's achievements and links to subcategories.
    pub async fn category(
        &self,
        id: u32,
    ) -> Result<AchievementSummaryCategory, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/achievement-category/{id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List achievement references for the configured locale.
    pub async fn index(&self) -> Result<AchievementsIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/achievement/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch an achievement and its completion criteria.
    pub async fn get(&self, id: u32) -> Result<Achievement, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/achievement/{id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch the icon assets for an achievement.
    pub async fn media(&self, id: u32) -> Result<AchievementMedia, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/achievement/{id}"),
                crate::Namespace::Static,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use achievements().categories_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_achievement_categories_index(
        &self,
    ) -> Result<AchievementCategoryIndex, BlizzardAPIClientError> {
        self.achievements().categories_index().await
    }

    #[deprecated(
        note = "Use achievements().category() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_achievement_category(
        &self,
        id: u32,
    ) -> Result<AchievementSummaryCategory, BlizzardAPIClientError> {
        self.achievements().category(id).await
    }

    #[deprecated(
        note = "Use achievements().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_achievements_index(
        &self,
    ) -> Result<AchievementsIndex, BlizzardAPIClientError> {
        self.achievements().index().await
    }

    #[deprecated(note = "Use achievements().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_achievement(&self, id: u32) -> Result<Achievement, BlizzardAPIClientError> {
        self.achievements().get(id).await
    }

    #[deprecated(
        note = "Use achievements().media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_achievement_media(
        &self,
        id: u32,
    ) -> Result<AchievementMedia, BlizzardAPIClientError> {
        self.achievements().media(id).await
    }
}
