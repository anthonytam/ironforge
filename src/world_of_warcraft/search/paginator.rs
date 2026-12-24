use super::{SearchQuery, WorldOfWarcraftClient};
use crate::{Error, Result, world_of_warcraft::types::common::SearchResponse};
use serde::de::DeserializeOwned;
use std::marker::PhantomData;

/// A lazy sequence of search pages. Only the client is borrowed.
///
/// Configure the paginator before reading the first page. Drop it to stop
/// fetching. Pages are never prefetched or retained by the paginator.
/// The server's page count bounds traversal even when the total number of
/// results is unknown. A capped search can omit matches beyond that window.
///
/// ```no_run
/// # async fn example(wow: &ironforge::WorldOfWarcraftClient) -> ironforge::Result<()> {
/// let mut pages = wow.realms().search_pages(&Default::default()).page_size(10).max_pages(2);
/// while let Some(page) = pages.next_page().await? {
///     for hit in page.results {
///         println!("{}", hit.data.slug);
///     }
/// }
/// assert!(pages.is_finished());
/// # Ok(())
/// # }
/// ```
#[must_use = "call next_page() to fetch search results"]
pub struct SearchPaginator<'a, T> {
    client: &'a WorldOfWarcraftClient,
    document: String,
    namespace: String,
    query: SearchQuery,
    next: u32,
    size: Option<u32>,
    limit: Option<u32>,
    fetched: u32,
    finished: bool,
    reconfigured: bool,
    item: PhantomData<fn() -> T>,
}

impl WorldOfWarcraftClient {
    /// Paginate a custom search. `T` is one entry in the page's `results` array.
    /// An explicit `_page` sets the starting page. The query is copied once.
    /// Supply a namespace family without a region suffix.
    ///
    /// ```no_run
    /// use ironforge::{Namespace, SearchQuery, world_of_warcraft::item::types::ItemSearchResponseItem};
    /// # async fn example(wow: &ironforge::WorldOfWarcraftClient) -> ironforge::Result<()> {
    /// let query = SearchQuery::new().field("level", "[100,200]").order_by("id:asc");
    /// let mut pages = wow.search_pages::<ItemSearchResponseItem>("item", Namespace::Static, &query);
    /// if let Some(page) = pages.next_page().await? {
    ///     println!("{} items on the first page", page.results.len());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn search_pages<T: DeserializeOwned>(
        &self,
        document: &str,
        namespace: impl AsRef<str>,
        query: &SearchQuery,
    ) -> SearchPaginator<'_, T> {
        SearchPaginator::new(self, document, namespace, query.clone())
    }
}

impl<'a, T> SearchPaginator<'a, T> {
    pub(in crate::world_of_warcraft) fn new(
        client: &'a WorldOfWarcraftClient,
        document: &str,
        namespace: impl AsRef<str>,
        mut query: SearchQuery,
    ) -> Self {
        // Keep the last selection for each reserved key. Zero is invalid for
        // both fields, so malformed raw values fail validation before I/O.
        let mut next = 1;
        let mut size = None;
        query.terms.retain(|(key, value)| {
            match key.as_str() {
                "_page" => next = value.parse().unwrap_or(0),
                "_pageSize" => size = Some(value.parse().unwrap_or(0)),
                _ => return true,
            }
            false
        });
        Self {
            client,
            document: document.to_owned(),
            namespace: namespace.as_ref().to_owned(),
            query,
            next,
            size,
            limit: None,
            fetched: 0,
            finished: false,
            reconfigured: false,
            item: PhantomData,
        }
    }

    /// Override the query's page size (1–1000) before reading any pages.
    pub fn page_size(mut self, size: u32) -> Self {
        self.reconfigured = self.fetched != 0;
        self.size = Some(size);
        self
    }

    /// Limit the number of pages yielded, regardless of the starting page.
    /// A limit of zero finishes immediately without making a request.
    pub fn max_pages(mut self, limit: u32) -> Self {
        self.reconfigured = self.fetched != 0;
        self.limit = Some(limit);
        self
    }

    /// Number of nonempty pages successfully yielded.
    pub fn pages_fetched(&self) -> u32 {
        self.fetched
    }

    /// True once the search is exhausted or the configured limit is reached.
    pub fn is_finished(&self) -> bool {
        self.finished || self.limit.is_some_and(|limit| self.fetched >= limit)
    }
}

impl<T: DeserializeOwned> SearchPaginator<'_, T> {
    /// Request one page, or return `Ok(None)` when finished.
    ///
    /// Errors and cancelled calls leave the page number unchanged. Invalid
    /// settings return a configuration error before contacting Blizzard.
    pub async fn next_page(&mut self) -> Result<Option<SearchResponse<T>>> {
        if self.is_finished() {
            return Ok(None);
        }
        if self.reconfigured {
            return Err(Error::ConfigurationError(
                "Configure pagination before fetching pages".into(),
            ));
        }
        if self.next == 0 {
            return Err(Error::ConfigurationError("Search pages start at 1".into()));
        }
        if self.size.is_some_and(|size| !(1..=1000).contains(&size)) {
            return Err(Error::ConfigurationError(
                "Page size must be between 1 and 1000".into(),
            ));
        }

        self.query.replace("_page", self.next);
        if let Some(size) = self.size {
            self.query.replace("_pageSize", size);
        }
        let page: SearchResponse<T> = self
            .client
            .search(&self.document, &self.namespace, &self.query)
            .await?;
        if page.page != self.next {
            return Err(Error::InvalidResponseError(format!(
                "Requested search page {}, received {}",
                self.next, page.page
            )));
        }
        if page.results.is_empty() {
            self.finished = true;
            return Ok(None);
        }
        self.fetched += 1;
        self.finished = page.page >= page.page_count;
        if !self.finished {
            self.next += 1;
        }
        Ok(Some(page))
    }
}
