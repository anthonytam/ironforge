//! Sparse and populated variants of retail responses. All data is synthetic.
use ironforge::world_of_warcraft::{
    achievements::types::Achievement,
    character_equipment::types::{CharacterEquippedItem, ItemSetLegacy},
    character_profile::types::CharacterProfileResponse,
    character_statistics::types::CombatRating,
    guild::types::GuildActivityItem,
    item::types::Item,
    journal::types::JournalEncounterSearchData,
    mount::types::Mount,
    pet::types::{PetAbilityResponse, PetResponse},
    quest::types::QuestResponse,
    reputations::types::ReputationFaction,
    title::types::Title,
    toy::types::Toy,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

fn link() -> Value {
    json!({"href":"https://example.invalid/ref"})
}
fn reference() -> Value {
    json!({"key":link(),"id":17,"name":"Example"})
}
fn kind() -> Value {
    json!({"type":"EXAMPLE","name":"Example"})
}

fn fixture(path: &str) -> Value {
    let cases: Value = serde_json::from_str(if path.starts_with("/profile/") {
        include_str!("fixtures/retail_profiles.json")
    } else {
        include_str!("fixtures/retail_game_data.json")
    })
    .unwrap();
    let mut body = cases[path]["body"].clone();
    assert!(body.is_object(), "{path}");
    body["_links"] = json!({"self":link()});
    body
}

// A successful decode alone would miss fields silently dropped by serde.
fn decode<T: DeserializeOwned>(body: Value) -> T {
    serde_ignored::deserialize(body, |path| panic!("unmodeled field {path}")).unwrap()
}

#[test]
fn renown_and_header_factions_can_omit_standard_tiers() {
    let faction: ReputationFaction = decode(json!({
        "_links":{"self":link()},"id":17,"name":"Example","is_renown":true,
        "can_paragon":true,"is_header":true,"header_shows_bar":false,
        "factions":[reference()],"player_faction":kind(),
        "renown_tiers":[{"level":1,"name":"One","rewards":[reference()]}]
    }));
    assert!(faction.reputation_tiers.is_none());
    assert_eq!(faction.renown_tiers[0].rewards[0].id, 17);
}

#[test]
fn collection_flags_can_be_missing_or_false() {
    let mut body = fixture("/data/wow/mount/17");
    for field in ["requirements", "source", "faction"] {
        body.as_object_mut().unwrap().remove(field);
    }
    let mount: Mount = decode(body.clone());
    assert!(mount.faction.is_none() && mount.requirements.is_none());
    body["requirements"] = json!({"classes":[reference()],"races":[reference()]});
    body["should_exclude_if_uncollected"] = json!(false);
    let mount: Mount = decode(body);
    assert_eq!(mount.requirements.unwrap().classes[0].id, 17);
    assert_eq!(mount.should_exclude_if_uncollected, Some(false));
    let mut toy = fixture("/data/wow/toy/17");
    toy.as_object_mut()
        .unwrap()
        .remove("should_exclude_if_uncollected");
    toy["source_description"] = json!("Example");
    assert!(decode::<Toy>(toy).should_exclude_if_uncollected.is_none());
    let mut pet = fixture("/data/wow/pet/17");
    for field in ["abilities", "source"] {
        pet.as_object_mut().unwrap().remove(field);
    }
    pet["should_exclude_if_uncollected"] = json!(true);
    assert!(decode::<PetResponse>(pet).abilities.is_empty());
    let mut ability = fixture("/data/wow/pet-ability/17");
    ability["cooldown"] = json!(2);
    assert_eq!(decode::<PetAbilityResponse>(ability).cooldown, Some(2));
}

#[test]
fn achievement_and_quest_trees_retain_links_and_rewards() {
    let mut a = fixture("/data/wow/achievement/17");
    a["criteria"] = json!({"id":1,"amount":1,"description":null,"operator":kind(),
        "show_progress_bar":true,"child_criteria":[{"id":2,"amount":2,"achievement":reference(),
        "description":"Child","is_gold":false,"faction":kind()}]});
    a["reward_item"] = reference();
    a["prerequisite_achievement"] = reference();
    a["guild_reward_items"] = json!([reference()]);
    a["reward_description"] = json!("Example");
    a["requirements"] = json!({"faction":kind()});
    let criteria = decode::<Achievement>(a).criteria.unwrap();
    assert_eq!(
        criteria.child_criteria[0].achievement.as_ref().unwrap().id,
        17
    );
    let mut q = fixture("/data/wow/quest/17");
    q["type"] = reference();
    q["is_daily"] = json!(false);
    q["is_weekly"] = json!(true);
    q["is_repeatable"] = json!(true);
    q["requirements"] = json!({"classes":[reference()],"races":[reference()],
        "quests":{"operator":kind(),"conditions":[{"target":reference(),"must_be_incomplete":true}]},
        "reputations":[{"faction":reference(),"min_reputation":-10}]});
    q["rewards"] = json!({"currency":[{"reward":reference(),"value":3}],"honor":3,
        "skill":{"reward":reference(),"value":1},"spell":reference(),"trade_skill_spell":reference(),
        "follower":{"horde":{"id":3,"name":"Example"}}});
    let quest: QuestResponse = decode(q);
    assert_eq!(quest.rewards.unwrap().currency[0].value, 3);
    let mut title = fixture("/data/wow/title/17");
    title["source"] = json!({"type":kind(),"achievements":[reference()],"quests":[reference()]});
    assert_eq!(decode::<Title>(title).source.unwrap().quests.len(), 1);
}

#[test]
fn preview_and_equipped_items_preserve_nested_tooltips() {
    let display = json!({"display_string":"Example","color":{"r":1,"g":2,"b":3,"a":0.5}});
    let armor = json!({"value":12,"display":display});
    let links = json!({"display_string":"Example","links":[reference()]});
    let mut item = fixture("/data/wow/item/17");
    item["description"] = json!("Example");
    item["modified_crafting"] = json!({"id":17,"category":reference(),"description":"Example"});
    let mut preview = json!({
        "item":{"key":link(),"id":17},"quality":kind(),"name":"Example","media":{"key":link(),"id":17},
        "item_class":reference(),"item_subclass":reference(),"inventory_type":kind(),
        "armor":armor,"shield_block":armor,"container_slots":{"value":4,"display_string":"Slots"},
        "description":"Example","crafting_reagent":"Example","is_subclass_hidden":false,
        "modified_appearance_id":17,"modified_crafting_stat":[{"id":1,"name":"Example","type":"STAT"}],
        "name_description":display,"requirements":{"playable_classes":links},
        "stats":[{"type":kind(),"value":3,"is_equip_bonus":true,"display":display}],
        "sell_price":{"value":42,"display_strings":{"header":"Value","gold":"0","silver":"0","copper":"42"}},
        "set":{"item_set":reference(),"items":[{"item":reference()}],"effects":[],"display_string":"Set","legacy":"Old"}
    });
    item["preview_item"] = preview.clone();
    let preview_item = decode::<Item>(item).preview_item.unwrap();
    assert!(matches!(
        preview_item.set.unwrap().legacy,
        Some(ItemSetLegacy::Text(_))
    ));
    for field in ["container_slots", "crafting_reagent"] {
        preview.as_object_mut().unwrap().remove(field);
    }
    preview["slot"] = kind();
    preview["quantity"] = json!(1);
    preview["binding"] = kind();
    preview["set"]["legacy"] = json!(true);
    preview["requirements"] = json!({"playable_specializations":links,
        "skill":{"display_string":"Skill","profession":reference()},
        "reputation":{"faction":reference(),"min_reputation_level":1,"display_string":"Standing"},
        "faction":{"value":kind(),"display_string":"Faction"},
        "ability":{"spell":reference(),"display_string":"Ability"}});
    preview["upgrades"] = json!({"value":1,"max_value":2,"display_string":"Upgrade"});
    let equipped: CharacterEquippedItem = decode(preview);
    assert!(matches!(
        equipped.set.unwrap().legacy,
        Some(ItemSetLegacy::Flag(true))
    ));
}

#[test]
fn profiles_keep_house_links_and_distinguish_known_and_future_events() {
    let mut profile = fixture("/profile/wow/character/sample-realm/hero");
    profile["houses"] = json!([link()]);
    assert_eq!(decode::<CharacterProfileResponse>(profile).houses.len(), 1);
    let event: GuildActivityItem = decode(
        json!({"timestamp":123,"activity":{"type":"ENCOUNTER_COMPLETED"},
        "encounter_completed":{"encounter":reference(),"mode":kind()},"future_event":{"id":2}}),
    );
    assert_eq!(event.encounter_completed.unwrap().encounter.id, 17);
    assert_eq!(event.other.len(), 1);
    assert!(event.other.contains_key("future_event"));
    let rating: CombatRating = decode(json!({"rating":3,"rating_bonus":1.25}));
    assert!(rating.rating_normalized.is_none());
}

#[test]
fn journal_search_returns_localized_factions() {
    let data: JournalEncounterSearchData = decode(json!({"id":17,"name":{"en_US":"Example"},
        "instance":{"id":1},"faction":{"type":"HORDE","name":{"en_US":"Horde"}}}));
    assert_eq!(data.faction.unwrap().name["en_US"], "Horde");
}

#[test]
fn progression_and_season_details_preserve_optional_data() {
    use ironforge::world_of_warcraft::{
        connected_realm::types::ConnectedRealm,
        journal::types::{JournalExpansionResponse, JournalInstanceMode},
        mythic_keystone_leaderboard::types::{LeaderboardAffix, MythicKeystoneGroup},
        profession::types::RecipeResponse,
        pvp_season::types::PvpSeasonResponse,
        talent::types::{PvpTalentResponse, TalentResponse},
        tech_talent::types::TechTalentResponse,
    };
    let mut realm = fixture("/data/wow/connected-realm/17");
    realm["realm_locked_status"] =
        json!({"is_locked_for_pct":true,"is_locked_for_new_characters":false});
    assert!(
        decode::<ConnectedRealm>(realm)
            .realm_locked_status
            .unwrap()
            .is_locked_for_pct
    );
    let mut season = fixture("/data/wow/pvp-season/17");
    season["season_end_timestamp"] = json!(1700000000000_u64);
    assert!(
        decode::<PvpSeasonResponse>(season)
            .season_end_timestamp
            .is_some()
    );
    let mut recipe = fixture("/data/wow/recipe/17");
    recipe["modified_crafting_slots"] =
        json!([{"display_order":1,"slot_type":{"key":link(),"id":17}}]);
    recipe["rank"] = json!(2);
    assert_eq!(
        decode::<RecipeResponse>(recipe)
            .modified_crafting_slots
            .len(),
        1
    );
    let mut talent = fixture("/data/wow/talent/17");
    talent["overrides_spell"] = reference();
    assert!(decode::<TalentResponse>(talent).overrides_spell.is_some());
    let mut pvp = fixture("/data/wow/pvp-talent/17");
    pvp["overrides_spell"] = json!({"key":link(),"id":17});
    assert!(
        decode::<PvpTalentResponse>(pvp)
            .overrides_spell
            .unwrap()
            .name
            .is_none()
    );
    let mut tech = fixture("/data/wow/tech-talent/17");
    tech["socket_type"] = kind();
    assert!(decode::<TechTalentResponse>(tech).socket_type.is_some());
    let mut expansion = fixture("/data/wow/journal-expansion/17");
    expansion["world_bosses"] = json!([reference()]);
    assert_eq!(
        decode::<JournalExpansionResponse>(expansion)
            .world_bosses
            .len(),
        1
    );
    let mode: JournalInstanceMode =
        decode(json!({"mode":kind(),"players":5,"is_tracked":true,"is_timewalking":true}));
    assert_eq!(mode.is_timewalking, Some(true));
    let affix: LeaderboardAffix =
        decode(json!({"keystone_affix":reference(),"starting_level":2,"max_level":7}));
    assert_eq!(affix.max_level, Some(7));
    let group: MythicKeystoneGroup = decode(
        json!({"ranking":1,"duration":1,"completed_timestamp":1,
        "keystone_level":5,"members":[],"mythic_rating":{"rating":1.25,"color":{"r":1,"g":2,"b":3,"a":1.0}}}),
    );
    assert_eq!(group.mythic_rating.unwrap().rating, 1.25);
}

#[test]
fn character_specific_and_legacy_fields_are_typed() {
    use ironforge::world_of_warcraft::{
        character_collections::types::CharacterMount,
        character_hunter_pets::types::CharacterHunterPet,
        character_professions::types::CharacterProfession,
        character_specializations::types::CharacterSpecialization,
        character_statistics::types::CharacterStatisticsSummaryResponse,
        heirloom::types::HeirloomUpgradeRequirements,
    };
    let mount: CharacterMount = decode(json!({"mount":reference(),"is_character_specific":false}));
    assert_eq!(mount.is_character_specific, Some(false));
    let pet: CharacterHunterPet = decode(
        json!({"name":"Example","level":3,"creature":reference(),"slot":1,"is_summoned":true}),
    );
    assert_eq!(pet.is_summoned, Some(true));
    let profession: CharacterProfession =
        decode(json!({"profession":reference(),"specialization":{"name":"Example"}}));
    assert!(profession.specialization.unwrap().id.is_none());
    let spec: CharacterSpecialization =
        decode(json!({"specialization":reference(),"glyphs":[reference()]}));
    assert_eq!(spec.glyphs[0].id, 17);
    let mut stats = fixture("/profile/wow/character/sample-realm/hero/statistics");
    stats["corruption"] =
        json!({"corruption":4,"corruption_resistance":3,"effective_corruption":1});
    assert_eq!(
        decode::<CharacterStatisticsSummaryResponse>(stats)
            .corruption
            .unwrap()
            .effective_corruption,
        1
    );
    let requirements: HeirloomUpgradeRequirements =
        decode(json!({"level":{"display_string":"Level"},
        "faction":{"display_string":"Faction","value":kind()}}));
    assert!(requirements.faction.is_some());
}
