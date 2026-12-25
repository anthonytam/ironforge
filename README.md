# Ironforge

Ironforge is an async Rust client for the [World of Warcraft APIs](https://develop.battle.net/documentation/world-of-warcraft) on Battle.net.
Use it to look up items, read auction listings, or fetch character and guild
profiles in retail WoW. Optional features add Classic, Classic Era and Forever
auction houses. Ironforge returns typed Rust values and
handles application token renewal and rate limiting.

## Installation

Install [`ironforge-bnet`](https://crates.io/crates/ironforge-bnet) and import it as `ironforge` in Rust.
The example uses Tokio. Add both under `[dependencies]` in your `Cargo.toml`.

```toml
ironforge-bnet = "0.4.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The published crate supports retail WoW. For the unreleased 0.5.0 features,
including conditional polling, Classic and Forever, use the Git dependency
below. Add `rev` with a full commit SHA to pin a specific revision.

```toml
ironforge-bnet = { git = "https://github.com/Nullpoint-Inc/ironforge", features = ["wow"] }
```

## Look up a realm

Create a client in the [Battle.net developer portal](https://develop.battle.net/access/clients).
Set `BLIZZARD_CLIENT_ID` and `BLIZZARD_CLIENT_SECRET` in your environment,
then save this as `src/main.rs` and run `cargo run`.

```rust
use ironforge::{BlizzardAPIClient, Region};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = BlizzardAPIClient::builder()
        .client_id(env::var("BLIZZARD_CLIENT_ID")?)
        .client_secret(env::var("BLIZZARD_CLIENT_SECRET")?)
        .region(Region::US)
        .build()?;

    let wow = client.world_of_warcraft();
    let realm = wow.realms().get("area-52").await?;
    println!("{} (ID {})", realm.name, realm.id);
    Ok(())
}
```

Reuse the same client for other resources. For example, call
`wow.items().get(19019).await?` to look up an item or
`wow.achievements().index().await?` to list achievements.

## Classic and Forever auctions

Retail is enabled by default. Use the Git dependency with the `wow` feature
to access all editions from the same client.

```toml
ironforge-bnet = { git = "https://github.com/Nullpoint-Inc/ironforge", features = ["wow"] }
```

For a smaller build, set `default-features = false` and select
`wow-classic` (progression and Era), `wow-forever`, or both.

| Client method | Auction house discovery |
| --- | --- |
| `world_of_warcraft_classic()` | Connected realm ID |
| `world_of_warcraft_classic_era()` | Connected realm ID |
| `world_of_warcraft_forever()` | Ruleset ID |

Use `auction_house().index(id)` to discover houses, then
`auction_house().auctions(id, house_id)` for one snapshot. Forever also
offers per-house commodities. Its API is undocumented and may change.
The [auction example](https://github.com/Nullpoint-Inc/ironforge/blob/main/examples/README.md#classic-and-forever-auctions)
shows how to find IDs and download listings.

For repeated scans, [poll with validators](https://github.com/Nullpoint-Inc/ironforge/blob/main/examples/README.md#conditional-auction-polling)
to skip downloading and decoding unchanged snapshots on HTTP 304.

## Examples and API coverage

- [Discover realm slugs](https://github.com/Nullpoint-Inc/ironforge/blob/main/examples/basic_usage.rs) from the realm index.
- [Page through search results](https://github.com/Nullpoint-Inc/ironforge/blob/main/examples/search_pagination.rs) with filters and a page limit.
- [Request user authorization](https://github.com/Nullpoint-Inc/ironforge/blob/main/examples/README.md#wow-account-access) to read private WoW profiles and collections with the `wow.profile` scope.

See the [examples guide](https://github.com/Nullpoint-Inc/ironforge/blob/main/examples/README.md)
and [supported resources](https://github.com/Nullpoint-Inc/ironforge/blob/main/docs/coverage.md).

## Development and contributing

Clone the repository and run `cargo test --locked`. The default suite runs
without Battle.net credentials. To try the example with your credentials,
run `cargo run --locked --example basic_usage`.

[Open an issue](https://github.com/Nullpoint-Inc/ironforge/issues) to report a
bug or request an endpoint. For pull requests, see the
[contributing guide](https://github.com/Nullpoint-Inc/ironforge/blob/main/CONTRIBUTING.md).

## License

Ironforge is licensed under the [GNU Lesser General Public License v3.0 only](https://github.com/Nullpoint-Inc/ironforge/blob/main/LICENSE)
(`LGPL-3.0-only`). The [GNU GPL v3 text](https://github.com/Nullpoint-Inc/ironforge/blob/main/COPYING)
is included in `COPYING` as part of the LGPL terms.
