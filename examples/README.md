# Running the Ironforge examples

The [basic example](basic_usage.rs) fetches the US achievement index, then
looks up a realm by the slug returned in the realm index. It only reads public
game data. You do not need a character or a guild.

Use Rust 1.88 or newer. Set `BLIZZARD_CLIENT_ID` and `BLIZZARD_CLIENT_SECRET`
in the process environment with your Battle.net application credentials. The
example reads those variables directly and does not load a `.env` file.

From the repository root, run

```sh
cargo run --locked --example basic_usage
```

A missing or blank variable stops the example before authentication and
prints the name of the variable to set. Never commit credentials.

## Search pagination

The [pagination example](search_pagination.rs) lists two pages of US realms
in the America/New_York timezone. It uses the same credentials as the basic
example. Run it from a checkout of Ironforge 0.4.0 or newer.

```sh
cargo run --locked --example search_pagination
```

Use `search(&params).await?` when you want one page. For multiple pages,
use `search_pages(&params)` on items, item appearances, spells, creatures, mounts, realms,
connected realms, decor, fixtures, fixture hooks, rooms, media or Azerite essences. Journal encounters use `encounter_search_pages`.

For custom filters, use `search_with` or `search_pages_with` on the resource.
Journal encounters use `encounter_search_with` and `encounter_search_pages_with`.
The resource selects the document, namespace and result type. For other
documents, use the client's generic `search` and `search_pages` methods.

```rust
use ironforge::{SearchQuery, WorldOfWarcraftClient};

async fn list_items(wow: &WorldOfWarcraftClient) -> ironforge::Result<()> {
    let query = SearchQuery::new()
        .range("level", 100..=200)
        .any_of("quality.type", ["EPIC", "LEGENDARY"])
        .descending("level")
        .ascending("id");
    let mut pages = wow
        .items()
        .search_pages_with(&query)
        .page_size(50)
        .max_pages(3);

    while let Some(page) = pages.next_page().await? {
        for hit in page.results {
            println!("{}", hit.data.id);
        }
    }
    Ok(())
}
```

### Choosing the search window

- Set `_page` in typed parameters or call `SearchQuery::page` to start beyond
  page 1. The page limit counts pages returned from that starting point.
- Set the size and limit before the first fetch. The paginator's size overrides
  the query's `_pageSize`. Blizzard defaults to 100 entries and supports 1–1,000.
- A page can contain fewer results than requested. The paginator follows
  `page_count` and stops on an empty page, the last page or the configured limit.
  A zero limit makes no requests.
- Broad searches can expose only the first 1,000 matches. Check
  `result_count_capped == Some(true)` and narrow your filters when needed.
  Missing count fields mean the total is unknown.
- Use a stable sort such as `id:asc` where supported. Results can change
  between requests, so a full traversal can still skip or repeat entries.

### Stopping and retrying

Each `next_page()` call requests at most one logical page through the same
authenticated, rate-limited client. Break the loop to pause or drop the
paginator to stop. There is no background fetching. Dropping an in-flight
future leaves the cursor unchanged, though a request may already have reached
Blizzard.

After a request error, the next call tries the same page. Use the client's
[retry policy](#retrying-api-requests) for bounded retries. Surface persistent
errors to the caller. An unexpected page number returns
`Error::InvalidResponseError` without advancing.

## Following Blizzard links

Use typed resource methods for known endpoints. When Blizzard returns an
`Href`, use `wow.get_href_data::<T>(&href)` for the decoded data or
`wow.client.get_href_with_metadata::<T>(href)` for an `ironforge::ApiResponse<T>`
with the data, HTTP status and case-insensitive header lookup. Both methods
validate the link against the configured API origin.

```rust
use ironforge::{WorldOfWarcraftClient, world_of_warcraft::connected_realm::types::ConnectedRealm};

async fn example(wow: &WorldOfWarcraftClient) -> ironforge::Result<()> {
    let index = wow.connected_realms().index().await?;
    for href in index.connected_realms {
        let response = wow.client.get_href_with_metadata::<ConnectedRealm>(href).await?;
        println!("Realm {} updated {:?}", response.data.id, response.header("Last-Modified"));
    }
    Ok(())
}
```

## Handling errors

Use `err.http()` to inspect the final HTTP status, endpoint and optional
`retry_after` delay without parsing error text. Network and timeout errors
preserve their transport cause through `std::error::Error::source`.
For an example see [error handling](../MIGRATION.md#review-error-handling).

## Retrying API requests

The default client sends each GET once. Opt in with
`.retry_policy(ironforge::RetryPolicy::exponential())` on the client builder.
The default exponential policy allows three additional GETs. It uses full jitter,
starts at 500 ms and caps each delay at 15 seconds. Configure these with
`max_retries`, `initial_delay` and `max_delay`. Every attempt counts toward the quota.

Connection failures, timeouts while sending, 429 and 5xx responses are eligible.
If Retry-After exceeds the configured maximum, the client returns the error immediately.
A 401 can trigger one token refresh within the retry budget. OAuth requests, body
decoding failures and other client errors are not retried.

## Tracing

Ironforge emits `tracing` events. Your application controls filtering and output.
For example, add `tracing-subscriber` with the `env-filter` feature to the application
and initialize it once at startup.

```rust
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "ironforge=info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();
    // ...
}
```

You can control log verbosity with the `RUST_LOG` environment variable:
```
RUST_LOG=ironforge=debug cargo run
```

## WoW account access

Ironforge 0.4.0 supports Battle.net's [authorization code flow](https://community.developer.battle.net/documentation/guides/using-oauth/authorization-code-flow).
Use a server-side application with a registered HTTPS callback. Keep the application
secret on the server. Use a trusted callback URI from configuration.

When a signed-in user chooses to connect their account, create a pending request.

```rust
let pending = client.wow_authorization("https://example.org/battle-net/callback")?;
let redirect = pending.authorization_url();
```

Store `pending` in that user's server-side session with a short timeout and
redirect their browser to `redirect`. At the callback, take the pending request
out of the same session. Discard it on denial, timeout or missing parameters.
Pass the decoded callback values to the one-time exchange.

```rust
let token = pending.exchange(&state, &code).await?;
let wow = client.world_of_warcraft();
let account = wow.account(&token);
let profile = account.summary().await?;
let mounts = account.mounts().await?;
```

The exchange checks state and the granted `wow.profile` scope. Keep the token
private to this user. Avoid logging authorization URLs, callback parameters,
tokens or account data. To restore a securely stored grant, call
`UserToken::new` with its secret, actual granted scopes and remaining lifetime.
Use an absolute expiry in storage so that restoring a token cannot extend it.

On expiry or a 401, discard the token and request consent again. Check access
and scope on a 403. Account calls never fall back to application credentials.
Use `wow.account(&token)` for account endpoints. Public link helpers use
application credentials.

### Optional local verification

Run the ignored test with a consenting US account, the application credentials
above and a protected character. It checks all nine private routes and tries
up to three characters, preferring higher levels, if protected links return
404. The account test never runs in scheduled CI.

Set `BLIZZARD_EXPECT_COLLECTIONS` to a comma-separated list of collections
known to contain entries. The default is `mounts`. Choices are `decor`,
`heirlooms`, `mounts`, `pets`, `toys` and `transmogs`. Every collection route
is requested. A missing document fails the check even if its collection
could legitimately be empty. Only expected collections must have both a
link and typed entries.

For browser consent, register `https://localhost:8765/callback` for the
application. Install Python 3 and OpenSSL with `req -addext` support. For a
remote checkout, run this on the browser machine, replacing `user@host`.

```sh
ssh -N -L 127.0.0.1:8765:127.0.0.1:8765 user@host
```

In the checkout, run the following in a private terminal.

```sh
BLIZZARD_TEST_BROWSER=1 BLIZZARD_EXPECT_COLLECTIONS=mounts,pets,toys \
  cargo test --locked --test live_account -- --ignored --nocapture
```

Open `https://localhost:8765/` in a private browser session within five
minutes. Compare the temporary localhost certificate's SHA-256 fingerprint
with the terminal output before accepting it for this session. Sign in on
Battle.net. Close the tab and tunnel after the callback. The helper binds to
IPv4 loopback only. It passes the callback to the test through a private pipe.
The Rust client verifies state and exchanges the code.

Alternatively, leave `BLIZZARD_TEST_BROWSER` unset and supply a short-lived
`BLIZZARD_USER_TOKEN` with `wow.profile` and at least a minute remaining
through a local secret manager. Run
`cargo test --locked --test live_account -- --ignored`. Keep credentials,
callback URLs with query parameters and private responses out of logs and CI.

## Classic and Forever auctions

Use the same application credentials as the basic example. Run the
[auction house example](auction_houses.rs) with `classic`, `era` or `forever`.
With just an edition it lists US connected realm IDs or ruleset IDs. Add an
ID to see the available houses. Add a house ID to download one snapshot.
The sample IDs below can change.

```sh
cargo run --locked --features wow --example auction_houses -- classic
cargo run --locked --features wow --example auction_houses -- era
cargo run --locked --features wow --example auction_houses -- forever
cargo run --locked --features wow --example auction_houses -- forever 1
cargo run --locked --features wow --example auction_houses -- forever 1 110
```

Classic progression and Era use identical resource methods. Choose the client
before discovering realm and house IDs. Handle HTTP 404 separately from a
successful response with no listings.

```rust
let era = client.world_of_warcraft_classic_era();
let api = era.auction_house();
let houses = api.index(connected_realm_id).await?;
if let Some(house) = houses.auctions.first() {
    let snapshot = api.auctions(connected_realm_id, house.id).await?;
    println!("{} listings", snapshot.auctions.len());
}
```

Forever uses rulesets. Its commodities are scoped to the same house as the
listings. Each response may be large, so release it before the next request.

```rust
let forever = client.world_of_warcraft_forever();
let api = forever.auction_house();
let houses = api.index(ruleset_id).await?;
if let Some(house) = houses.auctions.first() {
    let commodities = api.commodities(ruleset_id, house.id).await?;
    println!("{} commodity listings", commodities.auctions.len());
}
```

## Conditional auction polling

The Git version of Ironforge supports conditional GETs without a separate
feature. Start with `Validators::default()` for a new market or restore a
previously saved value with Serde. The first request returns both the data
and the response headers. Subsequent requests send `If-Modified-Since` and
`If-None-Match` when their corresponding validators are available.

| Snapshot | Call on `auction_house()` |
| --- | --- |
| Retail listings | `auctions_if_modified(realm_id, &saved)` |
| Retail commodities | `commodities_if_modified(&saved)` |
| Classic or Era listings | `auctions_if_modified(realm_id, house_id, &saved)` |
| Forever listings | `auctions_if_modified(ruleset_id, house_id, &saved)` |
| Forever commodities | `commodities_if_modified(ruleset_id, house_id, &saved)` |

Here `realm_id` is the connected realm ID. Classic and Forever house indexes
also support `index_if_modified(scope_id, &saved)`. To make an unconditional
request with headers, use the corresponding `*_with_metadata` method.

Keep validators separate by edition, region, locale, connected realm or
ruleset, house and snapshot type. Store `response.validators()` only after
your snapshot write succeeds. Replace both validators together, even when
a new response omits one. Keep the last good data and validators on
`NotModified` or a request failure. A missing market remains an HTTP 404
error. If a server supplies no usable validators, the next poll performs an
ordinary GET. Every poll still consumes the client’s request budget.

See the [compiled polling example](../MIGRATION.md#replacing-get_last_update).
