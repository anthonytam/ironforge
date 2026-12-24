# World of Warcraft API coverage

The default `wow-retail` feature provides retail resources. `wow` enables all
editions. The new editions use application credentials. Their current scope
is market discovery and auctions.

| Resource | Classic progression and Era (`wow-classic`) | Forever (`wow-forever`) |
| --- | --- | --- |
| Connected realms | `index()`, `get(id)` | N/A |
| Rulesets | N/A | `index()`, `get(id)` |
| Auction houses | `index(connected_realm_id)` | `index(ruleset_id)` |
| Listings | `auctions(connected_realm_id, house_id)` | `auctions(ruleset_id, house_id)` |
| Commodities | No documented endpoint | `commodities(ruleset_id, house_id)` |

[Classic](https://community.developer.battle.net/documentation/world-of-warcraft-classic/game-data-apis)
uses `dynamic-classic` for progression and `dynamic-classic1x` for Era. An
advertised market may return HTTP 404. Live Classic listings were unavailable
during verification. The listing fields have synthetic coverage.

Forever uses `dynamic-forever`. These routes are [community documented](https://us.forums.blizzard.com/en/blizzard/t/wow-forever-api-what-works-so-far-plus-a-ts-client/60334)
and may change. House names can repeat and rulesets may expose overlapping
listings. Discover IDs in the configured region before requesting a snapshot.

## Retail

Ironforge supports the US, EU, KR, TW and CN regions. The groups below cover
retail Game Data and public Profile methods using application credentials.
Account profiles and collections require [user authorization](../examples/README.md#wow-account-access) with `wow.profile`. Protected character data includes position, bind position, currency,
statistics and house links. Additional top-level fields remain available in
`extra`. The account decor route can return HTTP 404 even when the account
index includes a link. The client propagates that error.
Browse the [resource modules](../src/world_of_warcraft) for individual methods.

### Game data

- Achievements
- Auction House
- Azerite Essence
- Connected Realm (index, detail and search)
- Covenant
- Creature
- Guild Crest
- Heirloom
- Housing Decor (decor, fixtures, fixture hooks and rooms with indexes, details and search)
- Item (detail, media, search, class and set indexes, class, subclass and set details)
- Item Appearance (detail, sets, slots and search)
- Journal
- Media Search
- Modified Crafting
- Mount
- Mythic Keystone Affix
- Mythic Keystone Dungeon
- Mythic Keystone Leaderboard
- Mythic Raid Leaderboard
- Neighborhood (map index, map detail and neighborhood detail)
- Pet
- Playable Class
- Playable Race
- Playable Specialization
- Power Type
- Profession
- PvP Season
- PvP Tier
- Quest
- Realm
- Region
- Reputations
- Spell
- Talent
- Tech Talent
- Title
- Toy
- Wow Token

### Profiles

- Account Profile (summary and protected character by ID)
- Account Collections (index, decor, heirlooms, mounts, pets, toys and transmogs)
- Character Achievements
- Character Appearance
- Character Collections (including decor and quantities)
- Character Encounters
- Character Equipment
- Character House (returns the JSON object pending verification of the response fields)
- Character Hunter Pets
- Character Media
- Character Mythic Keystone Profile
- Character Professions
- Character Profile
- Character PvP
- Character Quests
- Character Reputations
- Character Soulbinds
- Character Specializations (loadouts and selected class, specialization and hero talents)
- Character Statistics (attributes, combat ratings and weapon statistics)
- Character Titles
- Guild
