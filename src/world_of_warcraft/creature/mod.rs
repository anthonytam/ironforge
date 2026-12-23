pub mod types;

use super::{
    WorldOfWarcraftClient,
    types::common::SearchResponse,
    creature::types::{
        CreatureFamily, CreatureFamilyIndex, CreatureSearchParameters, CreatureSearchResponseItem,
        CreatureType, CreatureTypesIndex,
    },
};
use crate::{api_client::{ApiRequestHelper, BlizzardAPIClientError}, world_of_warcraft::creature::types::{Creature, CreatureDisplay, CreatureFamilyMedia}};

resource!(CreatureApi, creatures, {
    get(id: u32) -> Creature => get_creature;
    family_index() -> CreatureFamilyIndex => get_creature_family_index;
    display_media(id: u32) -> CreatureDisplay => get_creature_display_media;
    family(id: u32) -> CreatureFamily => get_creature_family;
    family_media(id: u32) -> CreatureFamilyMedia => get_creature_family_media;
    type_index() -> CreatureTypesIndex => get_creature_type_index;
    creature_type(id: u32) -> CreatureType => get_creature_type;
    search(params: &CreatureSearchParameters) -> SearchResponse<CreatureSearchResponseItem> => search_creatures;
});

impl WorldOfWarcraftClient {
    pub async fn get_creature(&self, id: u32) -> Result<Creature, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/creature/{id}"), "static")
            .await
    }

    pub async fn get_creature_family_index(
        &self,
    ) -> Result<CreatureFamilyIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/creature-family/index".to_string(), "static")
            .await
    }

    pub async fn get_creature_display_media(&self, id: u32) -> Result<CreatureDisplay, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/media/creature-display/{id}"), "static")
            .await
    }

    pub async fn get_creature_family(
        &self,
        id: u32,
    ) -> Result<CreatureFamily, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/creature-family/{id}"), "static")
            .await
    }

    pub async fn get_creature_family_media(&self, id: u32) -> Result<CreatureFamilyMedia, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/media/creature-family/{id}"), "static")
            .await
    }

    pub async fn get_creature_type_index(
        &self,
    ) -> Result<CreatureTypesIndex, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/creature-type/index".to_string(), "static")
            .await
    }

    pub async fn get_creature_type(&self, id: u32) -> Result<CreatureType, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/creature-type/{id}"), "static")
            .await
    }

    pub async fn search_creatures(
        &self,
        params: &CreatureSearchParameters,
    ) -> Result<SearchResponse<CreatureSearchResponseItem>, BlizzardAPIClientError> {
        let mut query = super::SearchQuery::new();
        if let Some(page) = params._page {
            query = query.page(page);
        }
        if let Some(order) = &params.orderby {
            query = query.order_by(order);
        }
        if let Some(value) = &params.name {
            let locale = params.locale.as_deref().unwrap_or("en_US");
            query = query.field(format!("name.{locale}"), value);
        }
        self.search("creature", "static", &query).await
    }
}

#[cfg(test)]
mod tests;
