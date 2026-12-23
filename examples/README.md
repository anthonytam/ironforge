# Running the Ironforge example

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
