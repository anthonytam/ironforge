pub mod types;

use super::{
    WorldOfWarcraftClient,
    creature::types::{
        CreatureFamily, CreatureFamilyIndex, CreatureSearchParameters, CreatureSearchResponseItem,
        CreatureType, CreatureTypesIndex,
    },
    types::common::SearchResponse,
};
use crate::{
    api_client::{ApiRequestHelper, BlizzardAPIClientError},
    world_of_warcraft::creature::types::{Creature, CreatureDisplay, CreatureFamilyMedia},
};

resource!(CreatureApi, creatures);

impl CreatureApi<'_> {
    pub async fn get(&self, id: u32) -> Result<Creature, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(format!("/data/wow/creature/{id}"), crate::Namespace::Static)
            .await
    }

    pub async fn family_index(&self) -> Result<CreatureFamilyIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/creature-family/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    pub async fn display_media(&self, id: u32) -> Result<CreatureDisplay, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/creature-display/{id}"),
                crate::Namespace::Static,
            )
            .await
    }

    pub async fn family(&self, id: u32) -> Result<CreatureFamily, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/creature-family/{id}"),
                crate::Namespace::Static,
            )
            .await
    }

    pub async fn family_media(
        &self,
        id: u32,
    ) -> Result<CreatureFamilyMedia, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/creature-family/{id}"),
                crate::Namespace::Static,
            )
            .await
    }

    pub async fn type_index(&self) -> Result<CreatureTypesIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/creature-type/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    pub async fn creature_type(&self, id: u32) -> Result<CreatureType, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/creature-type/{id}"),
                crate::Namespace::Static,
            )
            .await
    }

    pub async fn search(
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
            let default_locale = self.wow.client.locale().to_string();
            let locale = params.locale.as_deref().unwrap_or(&default_locale);
            query = query.field(format!("name.{locale}"), value);
        }
        self.wow
            .search("creature", crate::Namespace::Static, &query)
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use creatures().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_creature(&self, id: u32) -> Result<Creature, BlizzardAPIClientError> {
        self.creatures().get(id).await
    }

    #[deprecated(
        note = "Use creatures().family_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_creature_family_index(
        &self,
    ) -> Result<CreatureFamilyIndex, BlizzardAPIClientError> {
        self.creatures().family_index().await
    }

    #[deprecated(
        note = "Use creatures().display_media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_creature_display_media(
        &self,
        id: u32,
    ) -> Result<CreatureDisplay, BlizzardAPIClientError> {
        self.creatures().display_media(id).await
    }

    #[deprecated(note = "Use creatures().family() instead. This method will be removed in v1.0.0.")]
    pub async fn get_creature_family(
        &self,
        id: u32,
    ) -> Result<CreatureFamily, BlizzardAPIClientError> {
        self.creatures().family(id).await
    }

    #[deprecated(
        note = "Use creatures().family_media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_creature_family_media(
        &self,
        id: u32,
    ) -> Result<CreatureFamilyMedia, BlizzardAPIClientError> {
        self.creatures().family_media(id).await
    }

    #[deprecated(
        note = "Use creatures().type_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_creature_type_index(
        &self,
    ) -> Result<CreatureTypesIndex, BlizzardAPIClientError> {
        self.creatures().type_index().await
    }

    #[deprecated(
        note = "Use creatures().creature_type() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_creature_type(&self, id: u32) -> Result<CreatureType, BlizzardAPIClientError> {
        self.creatures().creature_type(id).await
    }

    #[deprecated(note = "Use creatures().search() instead. This method will be removed in v1.0.0.")]
    pub async fn search_creatures(
        &self,
        params: &CreatureSearchParameters,
    ) -> Result<SearchResponse<CreatureSearchResponseItem>, BlizzardAPIClientError> {
        self.creatures().search(params).await
    }
}

#[cfg(test)]
mod tests;
