//! Synthetic retail Game Data responses. Keep credentialed examples out of fixtures.
use ironforge::world_of_warcraft::{
    pet::types::{PetAbilityResponse, PetResponse},
    playable_class::types::{PlayableClassIndexResponse, PlayableClassResponse},
    profession::types::{ProfessionResponse, RecipeResponse},
    spell::types::SpellResponse,
    types::common::MediaReference,
};
use serde_json::{Value, from_value, json};

fn link() -> Value {
    json!({"href":"https://example.invalid/resource"})
}

fn reference() -> Value {
    json!({"key":link(),"id":7,"name":"Example"})
}

#[test]
fn detail_media_has_a_key_and_id_while_direct_links_stay_flat() {
    let media = json!({"key":link(),"id":9});
    let links = json!({"self":link()});
    let kind = json!({"type":"EXAMPLE","name":"Example"});
    let spell: SpellResponse = from_value(json!({
        "_links":links,"id":1,"name":"Example","description":"Example","media":media
    }))
    .unwrap();
    let pet: PetResponse = from_value(json!({
        "_links":links,"id":2,"name":"Example","description":"Example","media":media,
        "battle_pet_type":kind,"is_capturable":true,"is_tradable":false,"is_battlepet":true,
        "is_alliance_only":false,"is_horde_only":false,"abilities":[],"source":kind,
        "icon":"example","is_random_creature_display":false
    }))
    .unwrap();
    let ability: PetAbilityResponse = from_value(json!({
        "_links":links,"id":3,"name":"Example","media":media,"battle_pet_type":kind,"rounds":1
    }))
    .unwrap();
    let index: PlayableClassIndexResponse =
        from_value(json!({"_links":links,"classes":[reference()]})).unwrap();
    let class: PlayableClassResponse = from_value(json!({
        "_links":links,"id":7,"name":"Example","gender_name":{"male":"A","female":"B"},
        "power_type":reference(),"specializations":[],"media":media,"pvp_talent_slots":link(),
        "playable_races":[]
    }))
    .unwrap();
    assert_eq!(index.character_classes[0].id, class.id);
    assert_eq!(class.pvp_talent_slots.href, link()["href"]);
    let profession: ProfessionResponse = from_value(json!({
        "_links":links,"id":4,"name":"Example","description":"Example","media":media
    }))
    .unwrap();
    assert!(profession.skill_tiers.is_empty() && profession.icon.is_none());
    let recipe: RecipeResponse = from_value(json!({
        "_links":links,"id":5,"name":"Example","media":media,"reagents":[]
    }))
    .unwrap();
    assert!(recipe.description.is_none());
    for asset in [
        spell.media,
        pet.media,
        ability.media,
        class.media,
        profession.media,
        recipe.media,
    ] {
        assert_eq!(asset.id, 9);
        assert_eq!(asset.key.href, link()["href"]);
    }
    assert!(from_value::<MediaReference>(json!({"key":link()})).is_err());
}

#[test]
fn sparse_media_and_creature_type_references() {
    use ironforge::world_of_warcraft::{
        covenant::types::CovenantMediaResponse, creature::types::Creature,
        journal::types::JournalInstanceMediaResponse,
    };
    let mut data = json!({"_links":{"self":link()},"assets":[{"key":"icon","value":"example"}]});
    let journal: JournalInstanceMediaResponse = from_value(data.clone()).unwrap();
    assert!(journal.id.is_none() && journal.assets[0].file_data_id.is_none());
    data["assets"][0]["file_data_id"] = json!(42);
    let covenant: CovenantMediaResponse = from_value(data).unwrap();
    assert_eq!(covenant.assets[0].file_data_id, 42);
    assert!(covenant.id.is_none());
    let creature: Creature = from_value(json!({
        "_links":{"self":link()},"id":1,"name":"Example","type":reference(),
        "family":reference(),"creature_displays":[{"key":link(),"id":3}],"is_tameable":false
    }))
    .unwrap();
    assert_eq!(creature.creature_type.key.href, link()["href"]);
    assert_eq!(creature.creature_displays[0].id, 3);
}
