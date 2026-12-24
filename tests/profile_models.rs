//! Synthetic public Profile API shapes. No live character data is needed.
use serde_json::{Value, from_value, json};

fn link() -> Value {
    json!({"href":"https://example.invalid/resource"})
}

fn reference() -> Value {
    json!({"key":link(),"name":"Example","id":1})
}

fn character() -> Value {
    json!({"key":link(),"name":"Example","id":2,
        "realm":{"key":link(),"id":3,"name":"Example","slug":"example"}})
}

#[test]
fn guild_roster_is_separate_and_activity_can_be_empty() {
    use ironforge::world_of_warcraft::guild::types::{
        GuildActivityResponse, GuildResponse, GuildRosterResponse,
    };
    let links = json!({"self":link()});
    let guild = character();
    let summary:GuildResponse=from_value(json!({
        "_links":links,"id":2,"name":"Example","realm":guild["realm"],"faction":{"type":"A","name":"A"},
        "member_count":1,"roster":link(),"achievements":link(),"achievement_points":7,"created_timestamp":1
    })).unwrap();
    let compact = json!({"key":link(),"id":4});
    let roster: GuildRosterResponse = from_value(json!({
        "_links":links,"guild":guild,"members":[{"rank":1,"character":{
            "id":4,"name":"Example","level":10,"realm":{"key":link(),"id":3,"slug":"example"},
            "playable_class":compact,"playable_race":compact
        }}]
    }))
    .unwrap();
    assert_eq!(summary.member_count as usize, roster.members.len());
    assert!(roster.members[0].joined_timestamp.is_none());
    let activity: GuildActivityResponse =
        from_value(json!({"_links":links,"guild":guild})).unwrap();
    assert!(activity.activities.is_empty());
}

#[test]
fn achievements_preserve_unfinished_criteria_and_fractional_statistics() {
    use ironforge::world_of_warcraft::{
        character_achievements::types::{
            CharacterAchievement, CharacterAchievementStatisticsResponse,
        },
        guild::types::GuildAchievementsResponse,
    };
    let achievement =
        json!({"id":1,"achievement":reference(),"criteria":{"id":3,"is_completed":false}});
    let entry: CharacterAchievement = from_value(achievement.clone()).unwrap();
    assert!(entry.criteria.unwrap().amount.is_none());
    let summary:GuildAchievementsResponse=from_value(json!({
        "_links":{"self":link()},"guild":character(),"total_quantity":0,"total_points":0,
        "achievements":[achievement],"category_progress":[],"recent_events":[{"achievement":reference(),"timestamp":2}]
    })).unwrap();
    assert!(summary.achievements[0].completed_timestamp.is_none());
    assert!(summary.recent_activity[0].character.is_none());
    let stats: CharacterAchievementStatisticsResponse = from_value(json!({
        "_links":{"self":link()},"character":character(),"categories":[{"name":"Example",
        "statistics":[{"id":1,"name":"Example","quantity":3.5,"last_updated_timestamp":1}]}]
    }))
    .unwrap();
    assert_eq!(stats.categories[0].statistics[0].quantity, 3.5);
}
