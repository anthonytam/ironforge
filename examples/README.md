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
