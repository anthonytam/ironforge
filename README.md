# Ironforge

Ironforge is an async Rust client for the [World of Warcraft APIs](https://develop.battle.net/documentation/world-of-warcraft) on Battle.net.
Use it to look up items, read auction listings, or fetch character and guild
profiles for retail World of Warcraft. Ironforge returns typed Rust values and
handles authentication, token refresh and rate limiting.

## Installation

Ironforge is available from Git. The example uses Tokio. Add both under
`[dependencies]` in your application's `Cargo.toml`.

```toml
ironforge = { git = "https://github.com/anthonytam/ironforge", version = "0.3" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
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

The [runnable example](examples/basic_usage.rs) shows how to discover realm
slugs from the realm index. See [more examples](examples/README.md) and
[supported resources](docs/coverage.md).

## Development and contributing

Clone the repository and run `cargo test --locked`. The default suite runs
without Battle.net credentials. To try the example with your credentials,
run `cargo run --locked --example basic_usage`.

[Open an issue](https://github.com/anthonytam/ironforge/issues) to report a
bug or request an endpoint. For pull requests, see the
[contributing guide](CONTRIBUTING.md).
