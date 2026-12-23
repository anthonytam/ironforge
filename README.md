# Ironforge
A rust implementation of the [Battle.NET API](https://develop.battle.net/documentation).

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

## Model imports

Import models from their resource module, for example
`ironforge::world_of_warcraft::connected_realm::types::ConnectedRealm`.
The old `world_of_warcraft::types::<resource>` paths are deprecated until removal in v1.0.0.
Shared models such as `world_of_warcraft::types::common::Href` keep their existing paths.
The old `AuctionTimeLeft` enum re-export remains available without a warning so that
variant imports continue to compile. Migrate it to `world_of_warcraft::auction_house::types::AuctionTimeLeft` too.

## Implemented APIs
### General API Features
- [X] Proper error management
- [X] US/EU/KR/TW region API endpoints
- [X] CN region API endpoints
- [X] Namespace identification
- [X] Locale identification
### BattleNet OAuth API
- [X] All regions except CN
- [X] CN region endpoint
### World of Warcraft API
<details>
<summary>52/53 APIs Implemented</summary>
Game Data API:

- [X] Achievements
- [X] Auction House
- [X] Azerite Essence
- [X] Connected Realm
- [X] Covenant
- [X] Creature
- [X] Guild Crest
- [X] Heirloom
- [X] Item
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

### World of Warcraft Classic API
<details>
<summary>0/23 APIs Implemented</summary>
Game Data API:
  
- [ ] Auction House
- [ ] Connected Realm
- [ ] Creature
- [ ] Guild Crest
- [ ] Item
- [ ] Media Search
- [ ] Playable Class
- [ ] Playable Race
- [ ] Power Type
- [ ] PvP Season
- [ ] Realm
- [ ] Region
- [ ] Wow Token
      
Profile Data API:
- [ ] Account Profile
- [ ] Character Achievements
- [ ] Character Appearance
- [ ] Character Equipment
- [ ] Character Hunter Pets
- [ ] Character Media
- [ ] Character Profile
- [ ] Character PvP
- [ ] Character Specializations
- [ ] Character Statistics
- [ ] Guild
</details>

### Diablo III API
<details>
<summary>0/8 APIs Implemented</summary>
</details>

### Hearthstone API
<details>
<summary>0/4 APIs Implemented</summary>
</details>

### StarCraft II API
<details>
<summary>0/5 APIs Implemented</summary>
</details>

## Tracing & Logging
Ironforge uses the [`tracing`](https://docs.rs/tracing) ecosystem for structured, async-aware logging. This provides:
- Detailed logs for all API requests, responses, and errors
- Spans for token refresh, deserialization, and request coordination
- Configurable log levels (info, debug, warn, error, trace)
- Easy integration with `tracing-subscriber` for console, file, or JSON output

### Enabling Tracing
You can enable tracing on the Blizzard API client using the builder:

```rust
use ironforge::api_client::{BlizzardAPIClientBuilder, Region, Locale};
use tracing::Level;

let client = BlizzardAPIClientBuilder::new()
    .client_id("your_client_id")
    .client_secret("your_client_secret")
    .region(Region::US)
    .locale(Locale::en_US)
    .enable_tracing(true)
    .tracing_level(Level::DEBUG)
    .build()
    .expect("Failed to build client");
```

### Initializing Tracing
Before making requests, initialize a tracing subscriber in your main function:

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

### What Gets Logged?
- All API requests (endpoint, namespace, status, errors)
- Token refresh operations
- Deserialization attempts and results
- All errors, with context

### Example Output
```
INFO  ironforge::api_client > Sending API request to endpoint: /data/wow/realm/area-52
DEBUG ironforge::api_client > Making HTTP request to: https://us.api.blizzard.com/data/wow/realm/area-52?locale=en_US
INFO  ironforge::api_client > API request completed successfully with status: 200
```

See the `api_client` and `world_of_warcraft` modules for more details on what is traced.

## Testing

Run `cargo test --locked` for the default suite. It uses synthetic auction fixtures
and a loopback HTTP server. No Blizzard account is required. Use
`cargo check --locked --all-targets` to compile examples and ignored tests too.

### Live Blizzard smoke test

Export `BLIZZARD_CLIENT_ID` and `BLIZZARD_CLIENT_SECRET` in your shell, then run
`cargo test --locked --test live_blizzard -- --ignored`. This checks OAuth and public
US realm, connected realm and achievement data. It reads the process environment
only. A missing credential or failed API call fails the test.

The separate resource tests in the library also support a local, ignored `.env`.
Run one explicitly, for example
`cargo test --locked --lib test_item_functions -- --ignored`.
Some of these tests depend on particular player or guild records or download
large auction snapshots. They are excluded from the CI smoke test.

### GitHub Actions

Pull requests and pushes to main run the default suite without credentials.
Add two Actions repository secrets named `BLIZZARD_CLIENT_ID` and
`BLIZZARD_CLIENT_SECRET`. The live job runs on main every Monday at 09:17 UTC
or via **Actions → Ironforge tests → Run workflow** on main. Only the live test
execution step receives the credentials. Builds and pull request jobs do not.

## Conditional auction polling

Keep the validators alongside the last successfully processed snapshot for each
region, connected realm and locale. A conditional request returns the new data
or a bodyless HTTP 304. A server that omits validators will receive a normal GET.

```rust
use ironforge::{client::ConditionalResponse, world_of_warcraft::WorldOfWarcraftClient};

async fn poll(wow: &WorldOfWarcraftClient) -> Result<(), ironforge::error::BlizzardAPIClientError> {
    let api = wow.auction_house();
    let first = api.commodities_with_metadata().await?;
    // On a later poll, reuse first.validators() or a saved Last-Modified timestamp.
    match api.commodities_if_modified(first.validators()).await? {
        ConditionalResponse::Modified(snapshot) => println!("{}", snapshot.data.auctions.len()),
        ConditionalResponse::NotModified => {}
    }
    Ok(())
}
```

For realm auctions use `auctions_with_metadata(id)` and
`auctions_if_modified(id, validators)`. Plain `auctions` and `commodities` still return data directly.
