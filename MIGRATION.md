# Migrating Ironforge

## Upgrading from 0.4.0 to 0.5.0

While 0.5.0 is in development, use the [Git dependency](README.md#installation)
and pin a tested revision with Cargo’s `rev` field. Retail stays enabled by default and its
auction and realm types keep their original import paths. If your manifest
uses `default-features = false`, enable `wow-retail` explicitly to keep retail
methods. Choose `wow-classic` for both Classic variants and `wow-forever` for
Forever. Use `wow` for all editions.

The new clients share the application credentials and quota of the original
`BlizzardAPIClient`. Classic and Forever require a house ID for listings.
Only retail has region-wide commodities. See the [auction example](examples/README.md#classic-and-forever-auctions).

### Replacing get_last_update

`WorldOfWarcraftClient::get_last_update` makes a GET even if you only want
the timestamp. It is deprecated for removal in 1.0.0. Use
`client.get_href_with_metadata::<T>(href)` to obtain both the data and
`response.last_modified()` as an optional `SystemTime`. To poll a link, use
`client.get_href_if_modified::<T>(href, &validators)`.

For auctions, start with empty validators. The following example commits the
replacement validators only after processing succeeds.

```no_run
use ironforge::{ConditionalResponse, Validators, WorldOfWarcraftClient};
use ironforge::world_of_warcraft::auction_house::types::Auctions;

async fn poll(
    wow: &WorldOfWarcraftClient,
    realm_id: u32,
    saved: &mut Validators,
    process: impl FnOnce(Auctions) -> ironforge::Result<()>,
) -> ironforge::Result<()> {
    match wow.auction_house().auctions_if_modified(realm_id, saved).await? {
        ConditionalResponse::Modified(response) => {
            let next = response.validators();
            process(response.data)?;
            *saved = next;
        }
        ConditionalResponse::NotModified => {}
    }
    Ok(())
}
```

See [conditional polling](examples/README.md#conditional-auction-polling) for
storage and market selection.

## Upgrading from 0.3.1 to 0.4.0

Update the package in `Cargo.toml` and keep your existing `use ironforge::...` imports.

```toml
ironforge-bnet = "0.4.0"
```

Run `cargo check --all-targets` and review these changes in your application.

- [Retail responses](#retail-models-in-040) now represent more fields as
  `Option`. Update struct literals, field access and exhaustive matches on
  auction durations.
- [Profile responses](#profile-models-in-040) distinguish summary links from
  detailed resources. Check equipment, guild and character collection access.
- [Spell search](#search-responses-in-040) uses the shared page model. Check
  direct construction of search responses and custom trait implementations.

Existing single-page calls still work. [Pagination](examples/README.md#search-pagination)
and [user authorization](examples/README.md#wow-account-access) are opt-in.
Public requests continue to use application credentials.

## Retail models in 0.4.0

Include `AuctionTimeLeft::UNKNOWN` in exhaustive matches. This fallback
preserves the rest of the auction when Blizzard introduces a new duration.
It has no implied ordering or known time range. Its serialized spelling
is `UNKNOWN`, regardless of the original label.

New response fields cover character and guild references, equipment and
appearance, achievement categories, specialization trees, search results
and resource links. Update struct literals to include the new fields and
use `..` in patterns that only need a subset. Newly modeled optional fields
decode to `None` when absent. Missing lists such as `equipped_item_sets`
and journal search `sections` decode to empty vectors.

Allow for missing names on mounts, pets, pet abilities and their index entries,
as well as pet creature references. Mount faction and requirements, mount and
pet sources and descriptions, and `Toy.should_exclude_if_uncollected` now use
`Option`. An absent flag is distinct from `Some(false)`. Missing pet abilities
decode as an empty list.

Achievement and criteria descriptions, quest titles and descriptions, quest
area labels and quest reference names can be absent. Follow `child_criteria`
and `requirements.quests` recursively. Read the quest's wire field `type`
through `quest_type`. The existing `QuestReputationReward` name aliases the
shared `QuestReward` used for currency and skill rewards.

Handle missing `ItemRequirements.level`, equipped item level and context,
heirloom source description and upgrade item context. Missing heirloom bonus
lists decode as empty vectors. Match item set `legacy` on `ItemSetLegacy::Flag`
or `ItemSetLegacy::Text` when present. Combat ratings may provide `rating`,
`rating_normalized`, or both.

Use `covenant_progress.chosen_covenant` after unwrapping the optional
progress object on the character profile. The auction response exposes
the optional `commodities` link. Realm search returns localized category
names and a `realm_type` with localized names.

`Color.a` now uses `f64` to preserve fractional opacity. In `PreviewItem`,
`context`, `requirements` and `level` are optional. Omitted bonus lists, stats
and spells decode as empty vectors. Heirloom upgrades read the API’s
`binding` field into `binding_type`.

The quest index now exposes links to `areas`, `categories` and `types`. Use their
indexes and detail methods to discover quests. A quest may have a category
without an area. Reward money exposes `value` (copper) and `units`. Reward items
separate guaranteed `items` from `choice_of`, with optional quantities and requirements.

Mythic Keystone dungeon zones expose a `slug`. Their name and ID, dungeon
media and season end timestamps are optional. Dungeon details expose `is_tracked`.

Talent tree references may omit IDs. Read tree detail URLs through
`links.self_link.href` and media URLs through `media.key.href`. Restriction rows
use `f64`. Spell tooltip descriptions can be absent, and nodes without ranks
decode with empty lists. Tree and rank models now include hero trees,
choice tooltips and default points where applicable.

Use `items().class_index()` and `items().set_index()` to discover IDs. On
`ItemSubclassResponse`, replace `class_id` with `item_class.id`. The subclass
tooltip flag and set effect flag now use `Option<bool>` because Blizzard can
omit them or explicitly return false.

For spell, pet, pet ability, playable class, profession and recipe details,
use `media.key.href` and `media.id` on the shared `MediaReference`. Direct links
such as `pvp_talent_slots.href` are unchanged. Profession icons and recipe
descriptions are optional. Missing skill tiers decode as an empty list.

`creatures().display_media()` and `azerite_essences().media()` return documents
with `links`, `id` and `assets`. Embedded references still have `key` and `id`.
Creature types inside creature details use `creature_type.key.href`. Covenant
and journal media IDs and journal asset file IDs are optional.

Covenant abilities contain spell tooltips. Signature abilities and media are
optional. Soulbinds link to `talent_tree`. Conduit ranks expose `id` and `tier`.
Journal categories identify their `category_type`. Encounter items and sections
have IDs, while quantity, body text, encounter descriptions, instance areas
and modified crafting category names can be absent.

Reputation faction indexes expose `root_factions` alongside `reputation_factions`.
Check `reputation_tiers` before following its `key.href`. A header may list
child `factions` and a renown faction may supply `renown_tiers` instead.
Faction names may be absent. Standard tiers retain signed thresholds.

Tech talent
details use `links.self_link.href`, and trees may lack a playable class. Affix
names, descriptions and icons are optional.

Mythic raid Hall of Fame results expose ranked guilds through `entries` and
link to the raid via `journal_instance`. Keystone runs use `leading_groups`.
Their connected realm has an `href`, and each affix wraps `keystone_affix`
with a `starting_level`. PvP character keys are optional. Reward factions
expose `faction_type`, and PvP tier details use `links.self_link.href`.
Some PvP leaderboard entries omit their numeric ID. `LeaderboardSummary.id`
is now `Option<u32>`. Use `key.href` to identify brackets without IDs.

## Profile models in 0.4.0

- Character appearance crest emblems and borders use `MediaReference`. Read
  their URLs through `media.key.href`. A color can omit `rgba`.
- Character PvP summaries expose `brackets` as links. Bracket details still
  carry a typed bracket, and `tier.name` is optional.
- Paragon progress can omit `threshold`.
- Inactive soulbinds can omit traits and the active flag. Trait rows can
  carry an optional `trait_info` or a `conduit_socket`. Read the conduit and
  rank from the socket's optional `socket` field.
- Guild activity exposes `activity.activity_type`. For achievement events,
  read the character and achievement from `character_achievement`. Encounter
  completions have moved from `other` to `encounter_completed`, with an
  encounter reference and mode. Unknown payloads remain in `other`.


Guild summaries expose `member_count` and a `roster` link. Fetch members with
`guilds().roster(...)`. Compact roster references can omit names and join times.
Achievement completion timestamps and criteria amounts may be absent. Guild
recent activity reads `recent_events`. Character achievement statistics support
fractional quantities and categories without IDs.

The existing `character_*` fields now read the corresponding profile links.
Hunter pet and soulbind links and title display strings are optional. Equipped
items use `media.key.href`, structured name descriptions, `sockets` and linked
class and race requirements. Item references can omit names, and set membership
and effect information may be absent.

The collections index still exposes `collections.transmog`. Individual collection
summaries can omit `character`. Transmogs expose `appearance_sets` and `slots`.
Use `toy` and `heirloom` references and `upgrade.level`. Pet IDs use `u64` and
pet stats can omit species, quality and level.

Dungeon summaries can omit the character and difficulty details. Current
Mythic ratings, member realm names, profession tier links and quest completion
times are optional. Missing run lists, recipe lists and PvP brackets decode as
empty lists. Use `honor_level` and `honorable_kills` on PvP summaries. Check
`renown_level` as well as `tier` for reputation and read skill points on the
profession itself when no tiers are present.

Read specialization `loadouts` for selected class, specialization and hero
talents. The summary links the active hero tree via `active_hero_talent_tree`.
Character statistics expose `health`, `power`, `power_type` and optional combat
fields such as `strength` and `spell_crit` directly. Use the achievement
statistics endpoint for category-based counters.

## Search responses in 0.4.0

All typed searches return resource-specific aliases for
`SearchResponse<T>`. Existing calls to `wow.spells().search(&params)` still
return the same page type. You can now name it `spell::types::SpellSearchResponse`.

If you constructed the old standalone `SpellSearchResponse` directly, remove
the page-level `links` field and supply `result_count` and `result_count_capped`
as `None` when unknown. Each result still carries its spell URL in `hit.key.href`.
Spell detail and media responses keep their own `links` fields.

Use `SpellSearchResponseItem` instead of `SpellSearchResult`. Both names now
refer to the same type, so combine any separate trait implementations.
The alias `SpellSearchResult` is deprecated until v1.0.0.

## Package rename in 0.3.1

The package name changes from `ironforge` to `ironforge-bnet`. Keep your
`use ironforge::...` imports. If you follow Git main, replace your previous
dependency with the following entry and run `cargo check --all-targets`.

```toml
ironforge-bnet = { git = "https://github.com/Nullpoint-Inc/ironforge" }
```

For the 0.3.1 registry release, use `ironforge-bnet = "0.3.1"`. The package named
`ironforge` on crates.io is an unrelated project. Git tags through v0.3.0
keep their original package name.

## Upgrading from Ironforge 0.2

This guide covers changes from [v0.2.0](https://github.com/Nullpoint-Inc/ironforge/releases/tag/v0.2.0) to 0.3.0.
For Git dependencies, check the revision in your application's `Cargo.lock`.
The version number alone does not identify a Git revision.

## Update your build

Use Rust 1.88 or newer. Update the Git dependency version requirement to `"0.3"`. Ironforge uses edition 2024. Your application can
keep its own edition. Refresh Ironforge in your application's lockfile and
check all targets. If Cargo reports a conflict with an older `tower-http`
0.6 lock, update that package alongside Ironforge. Reqwest 0.13.5 needs at
least 0.6.8. The library uses Rustls and no longer requires native TLS.

## Switch to resource methods

Build a `BlizzardAPIClient` once and use `client.world_of_warcraft()`. The
existing `WorldOfWarcraftClient::get(client)` constructor also works.
[Basic usage](examples/basic_usage.rs) shows a complete application.

| Previous call | Preferred call |
| --- | --- |
| `wow.get_realm_index()` | `wow.realms().index()` |
| `wow.get_realm(slug.to_string())` | `wow.realms().get(slug)` |
| `wow.get_item(id)` | `wow.items().get(id)` |
| `wow.get_auctions(id)` | `wow.auction_house().auctions(id)` |
| `wow.get_commodity_auctions()` | `wow.auction_house().commodities()` |

Move model imports from `world_of_warcraft::types::<resource>` to
`world_of_warcraft::<resource>::types`. Shared models remain under
`world_of_warcraft::types::common`. Deprecated resource forwarding methods
and import aliases are scheduled for removal in v1.0.0. Move enum imports
too, even if a re-export does not produce a warning.

## Replace removed APIs

- Remove `ApiRequestHelper` imports and calls to `send_request`. Use the typed
  resource endpoint or `wow.search` for a search document.
- Replace `send_request_to_href` with `wow.get_href_data::<T>(&href)` for
  decoded data. For HTTP metadata, call
  `wow.client.get_href_with_metadata::<T>(href)` and read `data`, `status`
  and `header("Last-Modified")`. Use links from the configured regional API
  origin. The client rejects cross-origin links and does not follow redirects.
- Remove `enable_tracing` and `tracing_level` from the builder. Configure
  filtering in your [application subscriber](examples/README.md#tracing).

## Review error handling

Use `ironforge::Error` or the existing `BlizzardAPIClientError` name.
HTTP variants now carry `HttpError` instead of strings or named fields.
Use `err.http()` to inspect any HTTP failure, including OAuth failures.

```rust
fn report(err: &ironforge::Error) {
    if let Some(http) = err.http() {
        eprintln!("{} returned HTTP {}", http.endpoint, http.status);
        if let Some(delay) = http.retry_after {
            eprintln!("Server requested a wait of {delay:?}");
        }
    } else {
        eprintln!("{}", err.user_message());
    }
}
```

`Endpoint::Api(path)` and `Endpoint::Link(path)` contain paths without query
strings. Paths can identify players. Prefer the endpoint's Display output
for logs. Network and timeout variants carry `TransportError`. Use
`std::error::Error::source` for the underlying transport cause. Avoid
matching error text or depending on response bodies in diagnostics.

Retries are opt-in. Configure `RetryPolicy::exponential()` on the builder if
you want bounded retries. Clones share the token cache and rate limiter.
For separate clients using the same application, pass clones of one
`RateLimiter` to their builders. Limits are local to the process.

## Review response fields

| Area | Change to check |
| --- | --- |
| Item search | `quality` and `inventory_type` are optional categories. Read `type_value` and look up the display name with `name.get("en_US")`. |
| Azerite essence search | Each allowed specialization has an ID and localized names. Only detail responses require a link. |
| Search pages | Both `result_count` and `result_count_capped` can be absent. Treat missing counts as unknown. |
| Realm and journal search | Read localized names under `hit.data`. A journal instance can omit its name. |
| Mount and media search | Mount sources can be absent. Missing media assets decode to an empty list. |
| Specializations | Read `character_specializations` and `pet_specializations` separately. Detail media links are under `media.key.href`. |
| Character profiles | Appearance choice names and character media file IDs can be absent. Review field access on the canonical profile models. |

Old type aliases preserve import paths, but changes to fields and shared type
identities can affect struct literals, pattern matches and trait implementations.
Run `cargo check --all-targets` and your integration tests after migrating.
