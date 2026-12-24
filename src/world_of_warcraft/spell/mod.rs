pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{
    WorldOfWarcraftClient,
    spell::types::{SpellMediaResponse, SpellResponse, SpellSearchParameters, SpellSearchResponse},
};

resource!(SpellApi, spells);

impl<'a> SpellApi<'a> {
    /// Fetch spell details by ID.
    pub async fn get(&self, spell_id: u32) -> Result<SpellResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/spell/{spell_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch media assets for the specified spell ID.
    pub async fn media(&self, spell_id: u32) -> Result<SpellMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/spell/{spell_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Search spells and return one page of matches.
    pub async fn search(
        &self,
        params: &SpellSearchParameters,
    ) -> Result<SpellSearchResponse, BlizzardAPIClientError> {
        self.search_with(&self.search_query(params)).await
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
        Self::SEARCH.pages(self.wow, self.search_query(params))
    }

    /// Fetch one typed page using custom Blizzard search fields and operators.
    pub async fn search_with(
        &self,
        query: &crate::SearchQuery,
    ) -> crate::Result<SpellSearchResponse> {
        Self::SEARCH.fetch(self.wow, query).await
    }

    /// Paginate a custom query. The paginator owns a copy of the query.
    pub fn search_pages_with(
        &self,
        query: &crate::SearchQuery,
    ) -> crate::SearchPaginator<'a, types::SpellSearchResponseItem> {
        Self::SEARCH.pages(self.wow, query.clone())
    }

    const SEARCH: super::search::SearchEndpoint = super::search::SearchEndpoint {
        document: "spell",
        namespace: crate::Namespace::Static,
    };

    fn search_query(&self, params: &SpellSearchParameters) -> crate::SearchQuery {
        super::SearchQuery::ordered(params._page, params.orderby.as_deref()).localized(
            "name",
            params.name.as_deref(),
            params.locale.as_deref(),
            self.wow.client.locale(),
        )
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
