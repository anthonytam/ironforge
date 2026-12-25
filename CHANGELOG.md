# Changelog

## 0.5.0 (unreleased)

- Poll auction listings, commodities and house indexes with serializable
  `Validators`. A conditional HTTP 304 returns `ConditionalResponse::NotModified`
  without decoding a snapshot. Existing data-only methods remain available.
- Add `get_href_if_modified` and expose validators on `ApiResponse`.
  [Migrate from get_last_update](MIGRATION.md#replacing-get_last_update)
  before its removal in 1.0.0.

- Discover connected realms and auction houses for Classic progression and Era
  with `wow-classic`. Blizzard can return HTTP 404 for a listed realm or house.
- Discover rulesets, houses, listings and per-house commodities with the
  experimental `wow-forever` feature.
- Enable all editions with `wow`. Existing retail imports and calls remain
  available by default. See [Cargo feature selection](MIGRATION.md#upgrading-from-040-to-050)
  if you disable default features.

## [0.4.0](https://github.com/Nullpoint-Inc/ironforge/releases/tag/v0.4.0) — 2026-12-24

Ironforge now covers all 205 distinct routes in Blizzard’s retail World of
Warcraft Game Data and Profile catalogs. This release adds paginated search,
housing resources and user-authorized account access.

### Breaking changes

- Several retail and profile models now use optional fields, typed references
  and structured rewards. Update field access, struct literals and patterns
  using the [0.4.0 migration guide](MIGRATION.md#upgrading-from-031-to-040).
- Handle `AuctionTimeLeft::UNKNOWN` in exhaustive matches. An unfamiliar
  duration now preserves the rest of the auction snapshot.
- `SpellSearchResponse` now names the page returned by spell search. Each
  result retains its `key.href`. Use `SpellSearchResponseItem` in place of
  the deprecated `SpellSearchResult` alias.

### New features

- Fetch results on demand with [lazy pagination](examples/README.md#search-pagination)
  across all 14 searches. Existing single-page methods remain available.
  Use `SearchQuery` for ranges, inclusion and exclusion filters, and sorting
  by multiple fields.
- Search connected realms and item appearances. Discover item classes, sets,
  appearance sets and slots.
- Browse housing decor, fixtures, fixture hooks, rooms and neighborhoods.
  Look up character decor quantities and numbered houses.
- Use [Battle.net user authorization](examples/README.md#wow-account-access)
  for account summaries, protected characters and collections of decor,
  heirlooms, mounts, pets, toys and transmogs.

### Corrections

- Fix quest index and detail routes, talent tree node URLs, the character
  transmogs path and the namespace for Mythic Keystone data.
- Preserve nested achievement criteria, quest conditions and rewards, item
  previews, heirloom upgrades, crafting details and localized search fields.
- Correct media references, journal entries, covenant and soulbind data,
  reputation thresholds, renown tiers and sparse collectible records.
- Decode character loadouts, hero talents, combat statistics, equipment sets
  and sockets. Separate guild summaries from rosters and retain guild
  achievement and encounter events.
- Handle ongoing seasons, Keystone runs, Hall of Fame entries and PvP
  leaderboard characters without numeric IDs.

### Housing limitations

Numbered houses return the full JSON object while the response fields await
live verification. Account decor can return HTTP 404 even when the account
index provides a link. Ironforge propagates that error.

## [0.3.1](https://github.com/Nullpoint-Inc/ironforge/releases/tag/v0.3.1) — 2026-12-23

- Renamed the Cargo package to `ironforge-bnet` for crates.io. Rust imports
  still use `ironforge`. See the [Git dependency update](MIGRATION.md#package-rename-in-031).
- Declared `LGPL-3.0-only` in Cargo metadata and included both license texts in the crate.

## [0.3.0](https://github.com/Nullpoint-Inc/ironforge/releases/tag/v0.3.0) — 2026-12-23

See the [migration guide](MIGRATION.md) for call replacements, error handling
and a field-by-field guide to the model changes.

### Breaking changes

- Rust 1.88 or newer is required. The HTTP client uses Reqwest 0.13 with Rustls.
- Raw request helpers are private. Use typed resource methods or
  `get_href_with_metadata` for decoded data, HTTP status and headers.
  Authenticated links must use the configured regional origin. Redirects are disabled.
- HTTP error variants carry `HttpError`. Network and timeout errors carry
  `TransportError`. Use `Error::http()` for status, endpoint and retry information.
- Removed builder-level tracing controls. Configure the application's tracing subscriber.
- Updated response models for localized item categories, Azerite essence
  specializations, search result counts, realms, journals, mounts, media and
  character profiles. Review optional fields and uses of shared model types.

### Added and fixed

- Added grouped resource methods and resource-local model imports.
  Legacy forwarding methods and import aliases are deprecated until v1.0.0.
- Added typed namespaces and search queries that encode raw keys and values.
- Fixed token refresh and added shared rate limiting and opt-in bounded retries.
- Restricted diagnostic output to keep credentials and response bodies out of logs.

## [0.2.0](https://github.com/Nullpoint-Inc/ironforge/releases/tag/v0.2.0)

The July 16, 2025 snapshot introduced a fallible client builder, expanded
character and guild APIs, and corrected response decoding.
