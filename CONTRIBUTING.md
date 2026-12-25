# Contributing to Ironforge

For a bug report, include the resource, region, expected behavior and a
minimal reproduction. Remove credentials, personal data and authorization
headers before sharing examples or logs.

## Adding an endpoint

1. Add the method to its resource in [world_of_warcraft](src/world_of_warcraft).
   Use the shared client for authentication and requests.
2. Put response models in the resource's `types.rs`. Reuse shared types
   from [common.rs](src/world_of_warcraft/types/common.rs) where appropriate.
3. Add a request case to [the retail tests](src/client/tests/contracts) and a
   matching synthetic response under `tests/fixtures/retail_*.json`. Use the
   documented namespace and distinct sample values for each path parameter.
   Update the inventory count when adding a route. Add separate assertions
   for significant fields and optional data that Blizzard can omit.
4. Update the [coverage list](docs/coverage.md) if the supported resources change.
   Describe any changes to public methods or models in your pull request.

## Rust support

Ironforge uses Rust 2024 and requires Rust 1.88 or newer. CI checks all targets
with the minimum compiler and runs the test suite on stable Rust. To check
the minimum version locally, run

```sh
rustup toolchain install 1.88.0 --profile minimal
cargo +1.88.0 check --locked --all-targets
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

Run `cargo test --locked --lib client::tests::contracts` to check the retail
request inventory. Each case invokes a public method and expects one GET with
the exact path, query parameters, namespace and bearer credential. An application
token is shared within a resource group. Account calls use a separate user grant.
The harness inserts synthetic self links and empty search pages. Keep real
account data, character names and API responses out of fixtures.

Run `cargo test --locked` for the default suite. It uses synthetic auction fixtures
and a loopback HTTP server. No Blizzard account is required. Use
`cargo check --locked --all-targets` to compile examples and ignored tests too.

### Public API compatibility

CI uses `cargo-semver-checks` to compare the public `ironforge` library with
the published `ironforge-bnet` package on crates.io. To run the same check
locally, use stable Rust and the pinned tool version.

```sh
cargo +stable install cargo-semver-checks --version 0.52.0 --locked
cargo +stable semver-checks check-release
```

Review reported changes before merging. Preserve existing callers when a
break is accidental. For an intentional break, update the package version
and document the migration. Review behavioral changes separately, including
how responses deserialize and requests are retried.

### Dependency audit

CI checks the committed lockfile on pull requests, pushes to main, weekly runs
and manual runs. The audit fails on known vulnerabilities, yanked versions and
RustSec unmaintained advisories. To reproduce it locally with network access, run

```sh
cargo install cargo-audit --version 0.23.0 --locked
cargo audit --deny yanked --deny unmaintained
```

### Retail catalog check

Run `cargo test --locked --test live_blizzard -- --ignored retail_catalog` to compare the
fixture paths and namespace families with Blizzard's current Game Data and
Profile catalogs. This downloads two public documents without credentials.
Scheduled and manual live runs include this check. The normal PR suite stays
offline. When a new path has a nonnumeric parameter, update the sample values
in [catalog tests](tests/catalog/mod.rs).

### Live Blizzard tests

Export `BLIZZARD_CLIENT_ID` and `BLIZZARD_CLIENT_SECRET` in your shell, then run
`cargo test --locked --test live_blizzard -- --ignored`. This checks OAuth and public
data. Filter by `public_game_data` for the original US smoke test,
`localized_eu` for French realm and item checks, or `retail_game_data` for
the 159 non-auction Game Data routes. For example, run

```sh
cargo test --locked --test live_blizzard -- --ignored retail_game_data
```

The full check follows one representative result per index when available.
Known historical combinations and endpoints without a discovery route use
fixed samples. It never walks entire indexes. Each search requests one page
of at most three hits. The smoke test separately checks pagination with a
timezone filter and ascending IDs. Keep searches bounded. The test reads the process environment
only. A missing credential or failed API call fails the test.

Use the public suite for end-to-end checks. Resource-specific tests use
synthetic responses and run offline. The live binaries read exported
variables directly. They never load credentials from a local file.
Run the [account checks](examples/README.md#optional-local-verification)
and [large auction downloads](#live-request-budget) separately.

### Public Profile checks

Run 34 public Profile routes with application credentials. The numbered house
lookup is opt-in and runs only when you set `BLIZZARD_TEST_HOUSE`.

```sh
cargo test --locked --test live_blizzard -- --ignored public_profiles --nocapture
```

The US check discovers a hunter from the current PvP leaderboards. It
examines at most three characters for guild membership, then follows the
guild reference and a Keystone season from the character's history. No
profile payloads or character names are written to test logs.

Use these optional environment variables when a specific record is needed.

| Variable | Value |
|---|---|
| `BLIZZARD_TEST_CHARACTER` | US hunter as `realm-slug/character-name` with Keystone history |
| `BLIZZARD_TEST_GUILD` | US guild as `realm-slug/guild-slug` |
| `BLIZZARD_TEST_HOUSE` | House number for a known owner, omitted by default |
| `BLIZZARD_TEST_BRACKET` | PvP bracket, default `3v3` |
| `BLIZZARD_STRICT_PROFILES` | Set to require all sampled documents |

Discovery can encounter a character without bracket participation or soulbinds. The report distinguishes these 404s from successful decodes.
Explicit targets require success. Schema errors and unexpected statuses
always fail. Use the separate [account test](examples/README.md#optional-local-verification)
with a consenting user's grant for the nine private endpoints.

### Audit response fields

With the same application credentials, use a fresh directory outside the
checkout for each run. This command runs the public retail probes with field
reporting enabled. Each request uses the existing live budget.

```sh
audit_dir=$(mktemp -d)
IRONFORGE_FIELD_AUDIT_DIR="$audit_dir" cargo test --locked --lib field_audit::retail:: -- --ignored --test-threads=1 --nocapture
```

For both large auction downloads, run the following separately. Auditing
keeps a temporary JSON tree in memory alongside the typed response.

```sh
IRONFORGE_FIELD_AUDIT_DIR="$audit_dir" cargo test --locked --lib field_audit::auctions:: -- --ignored --test-threads=1
```

The library test binary records one JSON file per successful labeled US
route. Discovery calls, EU smoke checks and account requests are excluded.
Normal builds and integration test binaries omit the audit hook.

```sh
jq -r '.endpoint as $e | .fields | to_entries[] | select(.value.kind != "observed") | [$e, .key, .value.kind] | @tsv' "$audit_dir"/*.json | sort
```

Reports contain endpoint labels, model names, field paths, JSON type counts
and presence counts. Array indices collapse to `[]`. Compare each property's
count with the number of enclosing objects (`parents`). An array element
path counts all sampled elements. A null counts as present.

`ignored` marks the root of a subtree skipped during deserialization.
`captured` marks data preserved by known generic maps. Keep the explicit
flattened-field rules in `tests/field_audit/mod.rs` in sync with model
changes. `observed` includes descendants and does not prove typed coverage.
A sample cannot establish required fields or exhaust possible enum variants.
Review keys before sharing detailed reports. No scalar values or
response bodies are written.

### GitHub Actions

Pull requests and pushes to main run the default suite without credentials.
They also check Rustfmt, the minimum Rust version and the dependency audit.
Add two Actions repository secrets named `BLIZZARD_CLIENT_ID` and
`BLIZZARD_CLIENT_SECRET`. The live job runs on main every Monday at 09:17 UTC
or via **Actions → Ironforge tests → Run workflow** on main. Only the live test
execution step receives the credentials. Builds and pull request jobs do not.

The live job runs the catalog and smoke tests, then uses the library test
binary for retail probes so field inspection needs no extra requests. The
job summary and 14-day `retail-field-findings` TSV list ignored and generic
field paths. Each run reports all current findings against a target of zero.
Field warnings are advisory. Request and decoding failures still fail the
job. Large auction downloads and user grants stay manual.

## Publishing a release

[Publish to crates.io](.github/workflows/publish.yml) runs when a stable GitHub
Release is published. A push to main, a tag push, a draft or a prerelease
does not upload a crate.

The upload job uses [Trusted Publishing](https://crates.io/docs/trusted-publishing/).
GitHub OIDC provides short-lived credentials for `Nullpoint-Inc/ironforge`,
workflow `publish.yml`, environment `crates-io`. The environment accepts
only tags matching `v*`. Keep these settings in sync with crates.io if the
repository, workflow or environment is renamed.

### Release steps

1. Update the version in both Cargo files and the changelog. Merge the PR
   and check CI on the release commit.
2. Publish a stable GitHub Release targeting that commit with a tag matching
   the manifest version exactly, for example `v0.4.0`. Use the GitHub UI or
   `gh release create` with your own account.
3. Check the publishing workflow and the new version on crates.io. The
   workflow tests the release commit and verifies the package with a dry
   run before the separate upload job checks out the same commit.
   If authentication fails, verify the Trusted Publishing settings before
   rerunning the failed job.

## Live request budget

Keep each integration test binary under 240 API calls. Route each GET through
`support::send`, including each page of a search. It serializes requests and
waits 200 ms after each completion. Leave retries disabled. A 429 or rejected
credentials stop subsequent requests. The client also enforces its normal
rolling limits. OAuth and public documentation downloads are separate.

Limits are local to a process. Avoid overlapping jobs against the same
application credentials. The manual account and auction tests are separate
from the scheduled public checks.

For a local check of both large auction snapshots, set the application
credentials and run `cargo test --locked --test live_auctions -- --ignored`.
The connected realm defaults to US ID 11. Set `BLIZZARD_CONNECTED_REALM_ID`
to choose another. The test releases the realm snapshot before downloading
regional commodities.

### Classic and Forever auction checks

Enable all WoW editions to run the manual US probes. These use the application
credentials and request budget above. The tests select the first available
connected realm or ruleset and house. They make at most 13 GETs in total
and release each large snapshot before requesting the next.

```sh
cargo test --locked --features wow --test live_auctions -- --ignored editions:: --nocapture --test-threads=1
```

To audit the same requests for ignored fields, use the following command
instead. Supply an empty directory for each run. The reports contain field
paths, types and counts. Keep the test output local.

```sh
IRONFORGE_FIELD_AUDIT_DIR="$(mktemp -d)" cargo test --locked --features wow --lib -- --ignored field_audit::editions:: --nocapture --test-threads=1
```

A Classic market returning HTTP 404 is reported as unavailable. Its response
schema remains unverified. Other failures, including missing discovery data,
fail the test. Forever checks require successful responses throughout.

### Conditional snapshot verification

Run the manual revalidation tests separately from the full snapshot suite.
The tests use the same application credentials and budget. They issue four
US retail requests and, with Forever enabled, six additional requests.
An unchanged snapshot should produce HTTP 304. A fresh HTTP 200 must carry
changed validators. Classic polling has offline contracts while live
snapshots remain unavailable.

```sh
cargo test --locked --features wow --test live_auctions -- --ignored conditional:: --nocapture --test-threads=1
```
