pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{
    WorldOfWarcraftClient,
    types::common::SearchResponse,
    spell::types::{
        SpellMediaResponse, SpellResponse, SpellSearchParameters, SpellSearchResponseItem,
    },
};

resource!(SpellApi, spells, {
    get(spell_id: u32) -> SpellResponse => get_spell;
    media(spell_id: u32) -> SpellMediaResponse => get_spell_media;
    search(params: &SpellSearchParameters) -> SearchResponse<SpellSearchResponseItem> => search_spells;
});

impl WorldOfWarcraftClient {
    pub async fn get_spell(&self, spell_id: u32) -> Result<SpellResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/spell/{spell_id}"), "static")
            .await
    }

    pub async fn get_spell_media(
        &self,
        spell_id: u32,
    ) -> Result<SpellMediaResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(format!("/data/wow/media/spell/{spell_id}"), "static")
            .await
    }

    pub async fn search_spells(
        &self,
        params: &SpellSearchParameters,
    ) -> Result<SearchResponse<SpellSearchResponseItem>, BlizzardAPIClientError> {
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
        self.search("spell", "static", &query).await
    }
}
