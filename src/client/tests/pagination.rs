use super::{get, setup, setup_with_tokens};
use crate::{Error, Namespace, SearchQuery};
use serde_json::json;
use wiremock::{
    MockServer, ResponseTemplate,
    matchers::{header, query_param},
};

const PATH: &str = "/data/wow/search/item";

async fn page(server: &MockServer, number: u32, count: u32, results: &[u32]) {
    get(PATH)
        .and(header("Battlenet-Namespace", "static-us"))
        .and(query_param("_page", number.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "page":number, "pageCount":count, "pageSize":results.len(),
            "maxPageSize":2, "results":results
        })))
        .expect(1)
        .mount(server)
        .await;
}

#[tokio::test]
async fn lazy_pages_follow_page_count_without_prefetch_or_a_final_probe() {
    let (server, wow) = setup().await;
    page(&server, 1, 3, &[1]).await;
    page(&server, 2, 3, &[2, 3]).await;
    page(&server, 3, 3, &[4]).await;
    let mut pages = wow
        .search_pages::<u32>("item", Namespace::Static, &SearchQuery::new())
        .page_size(2);
    assert!(server.received_requests().await.unwrap().is_empty());
    assert_eq!(pages.pages_fetched(), 0);
    for (index, expected) in [vec![1], vec![2, 3], vec![4]].into_iter().enumerate() {
        assert!(!pages.is_finished());
        let page = pages.next_page().await.unwrap().unwrap();
        assert_eq!(page.results, expected);
        assert_eq!(page.result_count, None);
        assert_eq!(pages.pages_fetched(), index as u32 + 1);
        assert_eq!(server.received_requests().await.unwrap().len(), index + 2); // includes OAuth
    }
    assert!(pages.is_finished());
    for _ in 0..2 {
        assert!(pages.next_page().await.unwrap().is_none());
    }
    assert_eq!(server.received_requests().await.unwrap().len(), 4);
}

#[tokio::test]
async fn starting_page_filters_and_size_override_survive_a_capped_search() {
    let (server, wow) = setup().await;
    for number in [4, 5] {
        get(PATH)
            .and(query_param("_page", number.to_string()))
            .and(query_param("_pageSize", "2"))
            .and(query_param("name.fr_FR", "A & B"))
            .and(query_param("quality.type!", "POOR||COMMON"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "page":number, "pageCount":500, "pageSize":2, "maxPageSize":2,
                "resultCountCapped":true, "results":[7,8]
            })))
            .expect(1)
            .mount(&server)
            .await;
    }
    let mut pages = {
        let query = SearchQuery::new()
            .page(1)
            .page_size(100)
            .field("name.fr_FR", "A & B")
            .field("_page", "4")
            .exclude("quality.type", "POOR||COMMON")
            .field("_pageSize", "3");
        wow.search_pages::<u32>("item", "static", &query)
            .page_size(2)
            .max_pages(2)
    };
    for n in [4, 5] {
        let page = pages.next_page().await.unwrap().unwrap();
        assert_eq!(page.page, n);
        assert_eq!(page.result_count_capped, Some(true));
    }
    assert!(pages.is_finished());
    assert_eq!(pages.pages_fetched(), 2);
    assert!(pages.next_page().await.unwrap().is_none());
    for request in server.received_requests().await.unwrap().iter().skip(1) {
        for key in ["_page", "_pageSize"] {
            assert_eq!(
                request.url.query_pairs().filter(|(k, _)| k == key).count(),
                1
            );
        }
    }
}

#[tokio::test]
async fn invalid_parameters_and_zero_budget_make_no_requests() {
    let (server, wow) = setup_with_tokens(0).await;
    for query in [
        SearchQuery::new().page(0),
        SearchQuery::new().field("_page", "abc"),
        SearchQuery::new().page_size(0),
        SearchQuery::new().field("_pageSize", "bad"),
        SearchQuery::new().page_size(1001),
    ] {
        let mut pages = wow.search_pages::<u32>("item", "static", &query);
        assert!(matches!(
            pages.next_page().await,
            Err(Error::ConfigurationError(_))
        ));
    }
    let mut none = wow
        .search_pages::<u32>("item", "static", &SearchQuery::new())
        .max_pages(0);
    assert!(none.is_finished());
    assert!(none.next_page().await.unwrap().is_none());
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn empty_search_yields_no_pages() {
    let (server, wow) = setup().await;
    page(&server, 1, 0, &[]).await;
    let mut pages = wow.search_pages::<u32>("item", "static", &SearchQuery::new());
    assert!(pages.next_page().await.unwrap().is_none());
    assert!(pages.is_finished());
    assert_eq!(pages.pages_fetched(), 0);
    assert!(pages.next_page().await.unwrap().is_none());
}

#[tokio::test]
async fn errors_and_repeated_pages_do_not_advance_or_consume_the_limit() {
    let (server, wow) = setup().await;
    page(&server, 1, 3, &[1]).await;
    for response in [
        ResponseTemplate::new(503),
        ResponseTemplate::new(200).set_body_json(json!({})),
        ResponseTemplate::new(200).set_body_json(json!({
            "page":1,"pageSize":1,"maxPageSize":1,"pageCount":3,"results":[1]
        })),
    ] {
        get(PATH)
            .and(query_param("_page", "2"))
            .respond_with(response)
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
    }
    page(&server, 2, 3, &[2]).await;
    let mut pages = wow
        .search_pages::<u32>("item", "static", &SearchQuery::new())
        .max_pages(2);
    assert_eq!(pages.next_page().await.unwrap().unwrap().page, 1);
    assert!(matches!(
        pages.next_page().await,
        Err(Error::ServiceUnavailableError(_))
    ));
    assert!(matches!(
        pages.next_page().await,
        Err(Error::DeserializationError(_))
    ));
    assert!(matches!(
        pages.next_page().await,
        Err(Error::InvalidResponseError(_))
    ));
    assert_eq!(pages.pages_fetched(), 1);
    assert!(!pages.is_finished());
    assert_eq!(pages.next_page().await.unwrap().unwrap().page, 2);
    assert!(pages.is_finished());
}

#[tokio::test]
async fn stopping_early_keeps_the_query_size_and_makes_no_extra_requests() {
    let (server, wow) = setup().await;
    page(&server, 1, 100, &[1]).await;
    {
        let mut pages =
            wow.search_pages::<u32>("item", "static", &SearchQuery::new().page_size(10));
        pages.next_page().await.unwrap().unwrap();
        assert!(!pages.is_finished());
    }
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    assert!(
        requests[1]
            .url
            .query_pairs()
            .any(|(k, v)| k == "_pageSize" && v == "10")
    );
}

#[tokio::test]
async fn cancelled_request_can_resume_the_same_page_with_transport_retries() {
    use std::{sync::Arc, time::Duration};
    let (server, mut wow) = setup().await;
    wow.client.retry_policy = crate::RetryPolicy::exponential()
        .max_retries(1)
        .max_delay(Duration::ZERO);
    let received = Arc::new(tokio::sync::Notify::new());
    let notify = received.clone();
    get(PATH)
        .and(query_param("_page", "1"))
        .respond_with(move |_: &wiremock::Request| {
            notify.notify_one();
            ResponseTemplate::new(200).set_delay(Duration::from_secs(30))
        })
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    get(PATH)
        .and(query_param("_page", "1"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "0"))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    page(&server, 1, 1, &[7]).await;

    let mut pages = wow.search_pages::<u32>("item", "static", &SearchQuery::new());
    tokio::select! {
        _ = received.notified() => {},
        result = pages.next_page() => panic!("unexpected completion: {result:?}"),
        _ = tokio::time::sleep(Duration::from_secs(5)) => panic!("request did not reach the server"),
    }
    assert_eq!(pages.pages_fetched(), 0);
    assert_eq!(pages.next_page().await.unwrap().unwrap().results, [7]);
    assert_eq!(pages.pages_fetched(), 1);
    assert!(pages.is_finished());
}
