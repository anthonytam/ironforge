pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{
    WorldOfWarcraftClient,
    spell::types::{SpellMediaResponse, SpellResponse, SpellSearchParameters, SpellSearchResponse},
};

resource!(SpellApi, spells);

impl<'a> SpellApi<'a> {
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
    ) -> Result<SpellSearchResponse, BlizzardAPIClientError> {
        self.search_request(params).fetch(self.wow).await
    }

    /// Search spells one page at a time, starting at the requested page.
    /// Only the client is borrowed. See [`SearchPaginator`](crate::SearchPaginator).
    ///
    /// ```no_run
    /// # use ironforge::world_of_warcraft::spell::types::SpellSearchParameters;
    /// # async fn example(wow: &ironforge::WorldOfWarcraftClient, params: &SpellSearchParameters) -> ironforge::Result<()> {
    /// let mut pages = wow.spells().search_pages(params).max_pages(2);
    /// while let Some(page) = pages.next_page().await? {
    ///     println!("Page {} of {}", page.page, page.page_count);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn search_pages(
        &self,
        params: &SpellSearchParameters,
    ) -> crate::SearchPaginator<'a, types::SpellSearchResponseItem> {
        self.search_request(params).pages(self.wow)
    }

    fn search_request(&self, params: &SpellSearchParameters) -> super::search::SearchRequest {
        let query = super::SearchQuery::ordered(params._page, params.orderby.as_deref()).localized(
            "name",
            params.name.as_deref(),
            params.locale.as_deref(),
            self.wow.client.locale(),
        );
        super::search::SearchRequest {
            document: "spell",
            namespace: crate::Namespace::Static,
            query,
        }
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
    ) -> Result<SpellSearchResponse, BlizzardAPIClientError> {
        self.spells().search(params).await
    }
}
