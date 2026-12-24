//! Optional drift check against Blizzard's documentation. No API credentials.
use serde::Deserialize;
use std::{collections::BTreeSet, time::Duration};

#[derive(Deserialize)]
struct Catalog {
    resources: Vec<Resource>,
}

#[derive(Deserialize)]
struct Resource {
    methods: Vec<Method>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Method {
    http_method: String,
    path: String,
    parameters: Vec<Parameter>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Parameter {
    name: String,
    default_value: Option<serde_json::Value>,
}

// Resolve documented placeholders using the same distinct synthetic inputs
// as the offline calls. Preserve literal segments and compound identifiers.
fn sample_path(template: &str) -> String {
    let mut parts = template.split('{');
    let mut path = parts.next().unwrap().to_owned();
    for (index, part) in parts.enumerate() {
        let (name, suffix) = part.split_once('}').unwrap();
        path.push_str(match name {
            "realmSlug" => "sample-realm",
            "nameSlug" => "sample-guild",
            "characterName" => "hero",
            "characterId" => "5000000000",
            "houseNumber" => "1",
            "pvpBracket" => "3v3",
            "slotType" => "HEAD",
            "raid" => "sample-raid",
            "faction" => "alliance",
            _ => ["17", "29", "41"]
                .get(index)
                .unwrap_or_else(|| panic!("Add a sample for {template}")),
        });
        path.push_str(suffix);
    }
    path
}

#[tokio::test]
#[ignore = "downloads the public Blizzard documentation catalogs"]
async fn retail_catalog() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()?;
    for (page, fixtures) in [
        (
            "game-data-apis",
            include_str!("../fixtures/retail_game_data.json"),
        ),
        (
            "profile-apis",
            include_str!("../fixtures/retail_profiles.json"),
        ),
    ] {
        let url = format!(
            "https://community.developer.battle.net/api/pages/content/documentation/world-of-warcraft/{page}.json"
        );
        let catalog: Catalog = client
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        let mut expected = BTreeSet::new();
        for method in catalog.resources.into_iter().flat_map(|r| r.methods) {
            assert_eq!(method.http_method, "GET", "{}", method.path);
            let namespace = method
                .parameters
                .iter()
                .find(|p| p.name == "namespace")
                .and_then(|p| p.default_value.as_ref()?.as_str())
                .expect("missing default namespace");
            // Regional token variants share one route. Compare namespace families.
            let (family, _) = namespace.split_once('-').unwrap();
            expected.insert((sample_path(&method.path), format!("{family}-us")));
        }
        let data: serde_json::Map<String, serde_json::Value> = serde_json::from_str(fixtures)?;
        let actual: BTreeSet<_> = data
            .into_iter()
            .map(|(path, case)| (path, case["namespace"].as_str().unwrap().to_owned()))
            .collect();
        assert!(
            actual == expected,
            "{page} missing {:?}, obsolete {:?}",
            expected.difference(&actual),
            actual.difference(&expected)
        );
    }
    Ok(())
}
