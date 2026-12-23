pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{
    WorldOfWarcraftClient,
    spell::types::{
        SpellMediaResponse, SpellResponse, SpellSearchParameters, SpellSearchResponseItem,
    },
    types::common::SearchResponse,
};

resource!(SpellApi, spells);

impl SpellApi<'_> {
    pub async fn get(&self, spell_id: u32) -> Result<SpellResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/spell/{spell_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    pub async fn media(&self, spell_id: u32) -> Result<SpellMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/spell/{spell_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    pub async fn search(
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
            let default_locale = self.wow.client.locale().to_string();
            let locale = params.locale.as_deref().unwrap_or(&default_locale);
            query = query.field(format!("name.{locale}"), value);
        }
        self.wow
            .search("spell", crate::Namespace::Static, &query)
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use spells().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_spell(&self, spell_id: u32) -> Result<SpellResponse, BlizzardAPIClientError> {
        self.spells().get(spell_id).await
    }

    #[deprecated(note = "Use spells().media() instead. This method will be removed in v1.0.0.")]
    pub async fn get_spell_media(
        &self,
        spell_id: u32,
    ) -> Result<SpellMediaResponse, BlizzardAPIClientError> {
        self.spells().media(spell_id).await
    }

    #[deprecated(note = "Use spells().search() instead. This method will be removed in v1.0.0.")]
    pub async fn search_spells(
        &self,
        params: &SpellSearchParameters,
    ) -> Result<SearchResponse<SpellSearchResponseItem>, BlizzardAPIClientError> {
        self.spells().search(params).await
    }
}
