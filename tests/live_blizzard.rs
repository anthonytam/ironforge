//! Public live suite for scheduled and manual checks. Large snapshots and user grants run separately.
mod catalog;
mod retail;
mod support;
use support::{client, send};

use ironforge::{
    Error as BlizzardAPIClientError, Locale, Region, SearchQuery,
    world_of_warcraft::{
        azerite_essence::types::AzeriteEssenceSearchParameters,
        item::types::ItemSearchParameters,
        realm::types::RealmSearchParameters,
        spell::types::{SpellSearchParameters, SpellSearchResponse},
    },
};
// Keep OAuth response bodies, request URLs and credentials out of public CI logs.
async fn checked<T>(endpoint: &str, request: impl Future<Output = ironforge::Result<T>>) -> T {
    let result = send(request).await;
    result.unwrap_or_else(|err| {
        use BlizzardAPIClientError::*;
        let reason = match err {
            AuthenticationError(_) => "authentication rejected",
            AccessTokenFetchError(_)
            | AccessTokenDeserializationError(_)
            | AccessTokenExpiredError(_) => "OAuth token failure",
            DeserializationError(_) => "unexpected response schema",
            RateLimitError(_) => "rate limited",
            NetworkError(_) | RequestTimeoutError(_) => "connection or timeout",
            HttpRequestError(details) => panic!("{endpoint} returned HTTP {}", details.status),
            _ => "API request failed",
        };
        panic!("{endpoint}: {reason}")
    })
}

#[tokio::test]
#[ignore = "requires BLIZZARD_CLIENT_ID and BLIZZARD_CLIENT_SECRET"]
async fn public_game_data() {
    let wow = client(Region::US, Locale::en_US);
    let realms = checked("realm index", wow.realms().index()).await;
    let first = realms.realms.first().expect("empty realm index");
    assert!(first.id > 0 && !first.slug.is_empty());
    let realm = checked("realm detail", wow.realms().get(&first.slug)).await;
    assert_eq!(realm.id, first.id);
    assert_eq!(realm.slug, first.slug);

    let spec = checked("specialization", wow.playable_specializations().get(62)).await;
    assert_eq!(spec.id, 62);
    let timezone = "America/New_York";
    let params = RealmSearchParameters {
        timezone: Some(timezone.into()),
        orderby: Some("id:asc".into()),
        ..Default::default()
    };
    let mut pages = wow.realms().search_pages(&params).page_size(3).max_pages(2);
    let mut ids = Vec::new();
    for expected in 1..=2 {
        let page = checked("realm search", pages.next_page())
            .await
            .expect("missing realm page");
        assert_eq!(page.page, expected);
        assert_eq!(page.results.len(), 3);
        for hit in page.results {
            assert!(hit.data.timezone == timezone);
            assert!(
                ids.last().is_none_or(|id| hit.data.id > *id),
                "expected distinct realms ordered by ID"
            );
            ids.push(hit.data.id);
        }
    }
    assert_eq!(pages.pages_fetched(), 2);
    assert!(pages.is_finished());
    assert!(
        checked("realm search limit", pages.next_page())
            .await
            .is_none()
    );

    // Reuse the observed IDs so this stays independent of individual realms.
    let query = SearchQuery::new()
        .range("id", ids[0]..=ids[5])
        .exclude_any("id", [ids[0], ids[1]])
        .any_of("timezone", [timezone, "America/Chicago"])
        .descending("timezone")
        .ascending("id")
        .page_size(4);
    let filtered = checked("custom realm search", wow.realms().search_with(&query)).await;
    let actual: Vec<_> = filtered.results.iter().map(|hit| hit.data.id).collect();
    assert_eq!(actual, ids[2..]);

    let matches = checked(
        "connected realm search",
        wow.connected_realms().search_with(
            &SearchQuery::new()
                .field("realms.timezone", timezone)
                .page_size(3),
        ),
    )
    .await;
    assert!(!matches.results.is_empty());
    assert!(matches.results.iter().all(|hit| {
        hit.data
            .realms
            .iter()
            .any(|realm| realm.timezone == timezone)
    }));

    let connected = checked("connected realm index", wow.connected_realms().index()).await;
    assert!(!connected.connected_realms.is_empty());
    let achievements = checked("achievement index", wow.achievements().index()).await;
    assert!(!achievements.achievements.is_empty());

    let item = checked("item detail", wow.items().get(19019)).await;
    assert_eq!(item.id, 19019);
    let heirloom = checked("heirloom detail", wow.heirlooms().get(1)).await;
    assert_eq!(heirloom.id, 1);

    let items = checked(
        "item search",
        wow.items().search(&ItemSearchParameters {
            _page: Some(1),
            name: Some("Thunderfury".into()),
            locale: Some("en_US".into()),
            orderby: None,
        }),
    )
    .await;
    assert!(
        items
            .results
            .iter()
            .any(|hit| hit.data.quality.is_some() && hit.data.inventory_type.is_some())
    );
    let spell = checked("spell detail", wow.spells().get(196607)).await;
    assert_eq!(spell.id, 196607);
    assert!(!spell.media.key.href.is_empty());

    let spells: SpellSearchResponse = checked(
        "spell search",
        wow.spells().search(&SpellSearchParameters {
            _page: Some(1),
            name: Some("Holy Shield".into()),
            locale: Some("en_US".into()),
            orderby: Some("id".into()),
        }),
    )
    .await;
    assert_eq!(spells.page, 1);
    assert!(!spells.results.is_empty());
    assert!(spells.results.iter().all(|hit| !hit.key.href.is_empty()));
    let essences = checked(
        "Azerite essence search",
        wow.azerite_essences()
            .search(&AzeriteEssenceSearchParameters {
                _page: Some(1),
                allowed_specializations_id: Some(65),
                orderby: None,
            }),
    )
    .await;
    assert!(essences.results.iter().any(|hit| {
        hit.data
            .allowed_specializations
            .iter()
            .any(|spec| spec.id == 65 && spec.name.contains_key("en_US"))
    }));
}

#[tokio::test]
#[should_panic(expected = "budget exhausted")]
async fn budget_rejects_excess_before_polling() {
    support::Budget::new(0).run(async { Ok(()) }).await.unwrap();
}

#[tokio::test]
#[should_panic(expected = "Live run stopped")]
async fn quota_response_stops_later_calls() {
    let mut budget = support::Budget::new(2);
    let err = ironforge::Error::RateLimitError(ironforge::HttpError {
        endpoint: ironforge::Endpoint::Api("/fixture".into()),
        status: 429,
        retry_after: None,
    });
    budget.run(async { Err::<(), _>(err) }).await.unwrap_err();
    budget.run(async { Ok(()) }).await.unwrap();
}

#[tokio::test]
async fn live_calls_are_spaced() {
    let mut budget = support::Budget::new(2);
    let start = tokio::time::Instant::now();
    budget.run(async { Ok(()) }).await.unwrap();
    budget.run(async { Ok(()) }).await.unwrap();
    assert!(start.elapsed() >= std::time::Duration::from_millis(200));
}
