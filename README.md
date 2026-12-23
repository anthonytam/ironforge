# Ironforge
Ironforge is an asynchronous Rust client for the World of Warcraft game data
and profile APIs on [Battle.net](https://develop.battle.net/documentation).

Start with the [runnable example](examples/README.md) or the
[migration guide for 0.2 users](MIGRATION.md). See the [changelog](CHANGELOG.md) for release notes.

## Rust support

Ironforge uses Rust 2024 and requires Rust 1.88 or newer. CI checks all targets
with the minimum compiler and runs the test suite on stable Rust. To check
the minimum version locally, run

```sh
rustup toolchain install 1.88.0 --profile minimal
cargo +1.88.0 check --locked --all-targets
```

## Resource accessors

Use the relevant resource on a `WorldOfWarcraftClient` to discover its endpoints.
These views borrow the client and share its connection pool, token and rate limits.
Direct endpoint methods on `WorldOfWarcraftClient` are deprecated and will be removed in v1.0.0.
For example, replace `wow.get_auctions(id)` with `wow.auction_house().auctions(id)`.
The compiler warning for each deprecated method shows its replacement.

```rust
async fn load(wow: &ironforge::world_of_warcraft::WorldOfWarcraftClient)
    -> Result<(), ironforge::error::BlizzardAPIClientError>
{
    let realms = wow.connected_realms().index().await?;
    let item = wow.items().get(19019).await?;
    let commodities = wow.auction_house().commodities().await?;
    Ok(())
}
```

See [basic usage](examples/basic_usage.rs) for setup.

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

Ironforge now uses Reqwest 0.13 with Rustls. The raw `send_request` and
`send_request_to_href` methods have been removed and `ApiRequestHelper` is
internal. Migrate to resource methods or the link helpers above.

## Model imports

Import models from their resource module, for example
`ironforge::world_of_warcraft::connected_realm::types::ConnectedRealm`.
The old `world_of_warcraft::types::<resource>` paths are deprecated until removal in v1.0.0.
Shared models such as `world_of_warcraft::types::common::Href` keep their existing paths.
The old `AuctionTimeLeft` enum re-export remains available without a warning so that
variant imports continue to compile. Migrate it to `world_of_warcraft::auction_house::types::AuctionTimeLeft` too.

## Handling errors

Use `err.http()` to inspect the final HTTP status, endpoint and optional
`retry_after` delay without parsing error text. Network and timeout errors
preserve their transport cause through `std::error::Error::source`.
For an example see [error handling](MIGRATION.md#review-error-handling).

## Implemented APIs
### General API Features
- [X] Structured HTTP errors and opt-in retries
- [X] US/EU/KR/TW region API endpoints
- [X] CN region API endpoints
- [X] Namespace identification
- [X] Locale identification
### BattleNet OAuth API
- [X] All regions except CN
- [X] CN region endpoint
### World of Warcraft API
<details>
<summary>Retail resource coverage</summary>

Checked entries indicate resource groups with implemented methods. Some
groups are partial. For example, the item class index is still missing.


Game Data API:

- [X] Achievements
- [X] Auction House
- [X] Azerite Essence
- [X] Connected Realm
- [X] Covenant
- [X] Creature
- [X] Guild Crest
- [X] Heirloom
- [X] Item (partial)
- [X] Journal
- [X] Media Search
- [X] Modified Crafting
- [X] Mount
- [X] Mythic Keystone Affix
- [X] Mythic Keystone Dungeon
- [X] Mythic Keystone Leaderboard
- [X] Mythic Raid Leaderboard
- [X] Pet
- [X] Playable Class
- [X] Playable Race
- [X] Playable Specialization
- [X] Power Type
- [X] Profession
- [X] PvP Season
- [X] PvP Tier
- [X] Quest
- [X] Realm
- [X] Region
- [X] Reputations
- [X] Spell
- [X] Talent
- [X] Tech Talent
- [X] Title
- [X] Toy
- [X] Wow Token

Profile Data API:
- [ ] Account Profile
- [X] Character Achievements
- [X] Character Appearance
- [X] Character Collections
- [X] Character Encounters
- [X] Character Equipment
- [X] Character Hunter Pets
- [X] Character Media
- [X] Character Mythic Keystone Profile
- [X] Character Professions
- [X] Character Profile
- [X] Character PvP
- [X] Character Quests
- [X] Character Reputations
- [X] Character Soulbinds
- [X] Character Specializations
- [X] Character Statistics
- [X] Character Titles
- [X] Guild
</details>

World of Warcraft Classic, Diablo III, Hearthstone and StarCraft II are
outside the current implementation.

## Tracing

Ironforge emits `tracing` events. Your application controls filtering and output.
Remove calls to `enable_tracing` and `tracing_level` when migrating existing code.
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

## Formatting and linting

To enable the pre-commit formatting check in this clone, run

```sh
rustup component add rustfmt clippy --toolchain stable
git config --local core.hooksPath .githooks
```

If you already use custom Git hooks, call `.githooks/pre-commit` from your
existing hook to keep both checks. The hook checks a temporary copy of the
staged files and leaves your index and working tree untouched. CI also checks
formatting on every pull request.

Run `cargo +stable fmt --all` to format, then review and stage your changes.
Run `cargo +stable clippy --locked --all-targets -- -D warnings` to check lints.

## Testing

Run `cargo test --locked` for the default suite. It uses synthetic auction fixtures
and a loopback HTTP server. No Blizzard account is required. Use
`cargo check --locked --all-targets` to compile examples and ignored tests too.

### Dependency audit

CI checks the committed lockfile on pull requests, pushes to main, weekly runs
and manual runs. The audit fails on known vulnerabilities, yanked versions and
RustSec unmaintained advisories. To reproduce it locally with network access, run

```sh
cargo install cargo-audit --version 0.23.0 --locked
cargo audit --deny yanked --deny unmaintained
```

### Live Blizzard smoke test

Export `BLIZZARD_CLIENT_ID` and `BLIZZARD_CLIENT_SECRET` in your shell, then run
`cargo test --locked --test live_blizzard -- --ignored`. This checks OAuth and public
US realm, connected realm, achievement and specialization data, plus typed
item and Azerite essence searches. It reads the process environment
only. A missing credential or failed API call fails the test.

The separate resource tests in the library also support a local, ignored `.env`.
Run one explicitly, for example
`cargo test --locked --lib test_item_functions -- --ignored`.
Some of these tests depend on particular player or guild records or download
large auction snapshots. They are excluded from the CI smoke test.

### GitHub Actions

Pull requests and pushes to main run the default suite without credentials.
They also check Rustfmt, the minimum Rust version and the dependency audit.
Add two Actions repository secrets named `BLIZZARD_CLIENT_ID` and
`BLIZZARD_CLIENT_SECRET`. The live job runs on main every Monday at 09:17 UTC
or via **Actions → Ironforge tests → Run workflow** on main. Only the live test
execution step receives the credentials. Builds and pull request jobs do not.

## Retrying API requests

The default client sends each GET once. Opt in with
`.retry_policy(ironforge::client::RetryPolicy::exponential())` on the client builder.
The default exponential policy allows three additional GETs. It uses full jitter,
starts at 500 ms and caps each delay at 15 seconds. Configure these with
`max_retries`, `initial_delay` and `max_delay`. Every attempt counts toward the quota.

Connection failures, timeouts while sending, 429 and 5xx responses are eligible.
If Retry-After exceeds the configured maximum, the client returns the error immediately.
A 401 can trigger one token refresh within the retry budget. OAuth requests, body
decoding failures and other client errors are not retried.
