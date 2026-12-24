//! Only compiled into the library test binary. Reuse the live suite's
//! discovery, assertions and request budget. Never persist response bodies.
#[path = "../retail/auctions.rs"]
mod auctions;
#[cfg(any(feature = "wow-classic", feature = "wow-forever"))]
#[path = "../editions/auctions.rs"]
mod editions;
#[path = "../retail/mod.rs"]
mod retail;
#[path = "../support/mod.rs"]
mod support;

use serde::{Serialize, de::DeserializeOwned};
use serde_ignored::Path;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};

pub(crate) struct Audit {
    dir: PathBuf,
    endpoint: &'static str,
}

pub(crate) fn current() -> Option<Audit> {
    let endpoint = support::ENDPOINT.try_with(|s| *s).ok()?;
    let dir = std::env::var_os("IRONFORGE_FIELD_AUDIT_DIR")?.into();
    Some(Audit { dir, endpoint })
}

impl Audit {
    pub(crate) async fn decode<T: DeserializeOwned>(
        self,
        response: reqwest::Response,
    ) -> crate::Result<T> {
        let invalid = || crate::Error::DeserializationError("Invalid API response".into());
        let bytes = response.bytes().await.map_err(|_| invalid())?;
        let (result, fields) = inspect::<T>(self.endpoint, &bytes).map_err(|_| invalid())?;
        fs::create_dir_all(&self.dir).expect("create audit directory");
        let path = self
            .dir
            .join(format!("{}.json", self.endpoint.replace(' ', "_")));
        let report = serde_json::json!({
            "endpoint": self.endpoint,
            "model": std::any::type_name::<T>(),
            "fields": fields,
        });
        fs::write(path, serde_json::to_vec_pretty(&report).unwrap()).expect("write audit report");
        Ok(result)
    }
}

#[derive(Default, Serialize)]
struct Field {
    count: usize,
    parents: usize,
    types: BTreeMap<&'static str, usize>,
    kind: &'static str,
}
type Fields = BTreeMap<String, Field>;

fn inspect<T: DeserializeOwned>(endpoint: &str, bytes: &[u8]) -> serde_json::Result<(T, Fields)> {
    let mut ignored = BTreeSet::new();
    let mut de = serde_json::Deserializer::from_slice(bytes);
    let result = serde_ignored::deserialize(&mut de, |path| {
        ignored.insert(normalize(&path));
    })?;
    de.end()?;
    let value: Value = serde_json::from_slice(bytes)?;
    let mut fields = Fields::new();
    visit(&value, "", &mut fields);
    let objects: BTreeMap<_, _> = fields
        .iter()
        .filter_map(|(k, f)| Some((k.clone(), *f.types.get("object")?)))
        .collect();
    fields.remove("");
    for (path, field) in &mut fields {
        let parent = path.rsplit_once('.').map_or("", |p| p.0);
        field.parents = if path.ends_with("[]") {
            field.count
        } else {
            objects[parent]
        };
        field.kind = if ignored.contains(path) {
            "ignored"
        } else {
            classify(endpoint, path)
        };
    }
    Ok((result, fields))
}

fn child(parent: &str, key: &str) -> String {
    let key = if key.len() <= 64
        && key.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
    {
        key
    } else {
        "<key>"
    };
    if parent.is_empty() {
        key.into()
    } else {
        format!("{parent}.{key}")
    }
}

fn normalize(path: &Path<'_>) -> String {
    match path {
        Path::Root => String::new(),
        Path::Map { parent, key } => child(&normalize(parent), key),
        Path::Seq { parent, .. } => format!("{}[]", normalize(parent)),
        Path::Some { parent }
        | Path::NewtypeStruct { parent }
        | Path::NewtypeVariant { parent } => normalize(parent),
    }
}

// Serde buffers flattened maps internally, bypassing deserialize_ignored_any.
fn classify(endpoint: &str, path: &str) -> &'static str {
    let (parent, key) = path.rsplit_once('.').unwrap_or(("", path));
    match (endpoint, parent) {
        ("guild activity", "activities[]")
            if !matches!(
                key,
                "character_achievement" | "encounter_completed" | "activity" | "timestamp"
            ) =>
        {
            "captured"
        }
        ("decor.get", "source[]") if key != "recipes" => "captured",
        ("house", "") => "captured",
        ("character_collections.index", "")
            if !matches!(
                key,
                "_links"
                    | "character"
                    | "mounts"
                    | "pets"
                    | "toys"
                    | "heirlooms"
                    | "transmogs"
                    | "decors"
            ) =>
        {
            "ignored"
        }
        _ => "observed",
    }
}

fn visit(value: &Value, path: &str, fields: &mut Fields) {
    let field = fields.entry(path.into()).or_default();
    field.count += 1;
    let ty = match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::String(_) => "string",
        Value::Number(n) if n.is_f64() => "float",
        Value::Number(_) => "integer",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    };
    *field.types.entry(ty).or_default() += 1;
    match value {
        Value::Object(map) => {
            for (key, v) in map {
                visit(v, &child(path, key), fields);
            }
        }
        Value::Array(items) => {
            let item = format!("{path}[]");
            for v in items {
                visit(v, &item, fields);
            }
        }
        _ => (),
    }
}

#[test]
fn field_counts_exclude_absent_values_and_collapse_array_indices() {
    #[derive(serde::Deserialize)]
    struct Page {
        results: Option<Vec<Item>>,
    }
    #[derive(serde::Deserialize)]
    struct Item {
        id: u32,
    }

    let (page, fields) = inspect::<Page>(
        "sample",
        br#"{"results":[{"id":1,"extra":"private-example"},{"id":2},{"id":3,"extra":null}]}"#,
    )
    .unwrap();
    assert_eq!(page.results.unwrap()[1].id, 2);
    let extra = &fields["results[].extra"];
    assert_eq!(extra.kind, "ignored");
    assert_eq!((extra.count, extra.parents), (2, 3));
    assert_eq!(extra.types, BTreeMap::from([("string", 1), ("null", 1)]));
    assert_eq!(fields["results[].id"].kind, "observed");
    assert!(
        !serde_json::to_string(&fields)
            .unwrap()
            .contains("private-example")
    );
    assert!(inspect::<Page>("sample", br#"{"results":[{}]}"#).is_err());
}

#[test]
fn generic_fields_are_retained() {
    use crate::world_of_warcraft::housing::types::Decor;
    let bytes = br#"{
        "_links":{"self":{"href":"example"}},
        "id":1,"name":"example","items":{"key":{"href":"example"},"id":2,"name":"item"},
        "source":[{"vendor":{"id":7}}]
    }"#;
    let (decor, fields) = inspect::<Decor>("decor.get", bytes).unwrap();
    assert!(decor.sources[0].other.contains_key("vendor"));
    assert_eq!(fields["source[].vendor"].kind, "captured");
}
