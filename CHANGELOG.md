# Changelog

## 0.4.0 (unreleased)

- Decode reputation headers and renown factions without standard tiers, unrestricted mounts and toys without a collection flag.
- Preserve nested achievement criteria, quest conditions and rewards, item previews, crafting details and localized encounter factions.
- Add typed guild encounter completions, character house links, equipment requirements and optional progression and collection fields. See [migration notes](MIGRATION.md#retail-models-in-040) for changes to required fields.

- Preserve auction snapshots when Blizzard returns an unfamiliar duration by mapping it to `AuctionTimeLeft::UNKNOWN`.
- Preserve retail response links, category hierarchies, localized search details, specialization data, equipment sets, character slugs and guild crests.
- Decode populated guild activity, crest media, PvP links, paragon progress and soulbind sockets.
- Accept PvP leaderboard entries without numeric IDs.
- Decode protected character positions, currency, statistics, account house links and unlocked battle pet slots.
- Added account collections for decor, heirlooms, mounts, pets, toys and transmogs.
- Added isolated user account profiles and protected character requests.
- Added server-side Battle.net authorization code exchange and scoped user tokens.
- Added character decor collections and numbered house lookups.
- Added neighborhood maps and lookup by map and neighborhood ID.
- Added housing decor, fixture, fixture hook and room catalogs with paginated search.
- Added item appearance detail, set and slot discovery, search and pagination.
- Added typed connected realm search with status and member time zone filters.
- Model character specialization loadouts, hero talents and combat statistics.
- Handle sparse character dungeon, Keystone, PvP, profession, quest and reputation progress.
- Use the plural character transmogs path and correct character collection summaries.
- Read character profile links, titles, equipped item references and socket lists.
- Separate guild summaries from rosters and decode sparse guild and character
  achievement progress.
- Model Mythic raid Hall of Fame entries, Keystone leaderboard runs, PvP
  characters, reward factions and tier details.
- Decode signed reputation thresholds, classless tech talent trees and unnamed
  Mythic Keystone affixes.
- Corrected covenant, soulbind, conduit and journal details and supported
  unnamed modified crafting categories.
- Fixed creature type references and media documents for Azerite essences,
  creature displays, guild crests, covenants and journal instances.
- Corrected embedded media links on spell, pet, pet ability, playable class,
  profession and recipe details and fixed the playable class index.
- Added `items().class_index()` and `items().set_index()` and corrected item
  class, subclass and set detail responses.
- Correct the talent tree nodes URL and preserve hero trees and rank choices.
- Use the dynamic namespace for Mythic Keystone data and handle ongoing seasons.
- Fixed quest area, category and type routes, index links and structured rewards.
- Fixed item previews and heirloom upgrades, including fractional color alpha.
  See the [retail model changes](MIGRATION.md#retail-models-in-040).
- Added `SearchQuery` helpers for Rust ranges, matching or excluding several
  values, and sorting by multiple fields with `ascending` and `descending`.
- All eight search parameter structs support `..Default::default()`. Custom
  queries now work directly on each resource for one page or multiple pages,
  with the result type and namespace selected automatically.
- Added [lazy pagination](examples/README.md#search-pagination) to all eight typed
  searches and custom queries. Set a page size and limit, then fetch pages on
  demand with `next_page()`. Existing single-page searches remain available.
- Added resource-specific response aliases for item, creature, mount, spell,
  journal encounter and Azerite essence searches, matching realm and media searches.
- **Breaking for direct model users**. The standalone `SpellSearchResponse`
  now names the page returned by spell search. The duplicate `SpellSearchResult`
  is a deprecated alias. See the [migration guide](MIGRATION.md#search-responses-in-040).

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
