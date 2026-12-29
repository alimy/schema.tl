//! The bridge module exported to TSX as `SchemaApi`.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use nsh_core::file_dialog::{FileFilter, SaveDialog};
use nsh_core::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::markdown;
use crate::schema::playground::{InputKind, actual_type, build_example, input_kind_of};
use crate::schema::search::Kind;
use crate::schema::{self, Schema, to_hex};

/// TL-schema data, search, detail metadata, the playground example,
/// Markdown parsing and schema file export.
#[module]
pub struct SchemaApi;

fn schema() -> &'static Arc<Schema> {
    static SCHEMA: std::sync::OnceLock<Arc<Schema>> = std::sync::OnceLock::new();
    SCHEMA.get_or_init(|| {
        schema::load_embedded().unwrap_or_else(|e| panic!("load embedded schema: {e}"))
    })
}

fn kind_str(kind: Kind) -> &'static str {
    kind.as_str()
}

fn input_kind_str(kind: InputKind) -> &'static str {
    match kind {
        InputKind::None => "none",
        InputKind::Text => "text",
        InputKind::Checkbox => "checkbox",
        InputKind::Number => "number",
    }
}

fn empty_detail(kind: &str, name: &str) -> Value {
    json!({
        "found": false,
        "kind": kind,
        "name": name,
        "title": "",
        "params": [],
        "resultType": "",
        "resultTypeActual": "",
        "doc": "",
        "tableTitle": "",
        "returnsWord": "",
        "emptyText": "",
        "constructors": [],
    })
}

fn param_json(p: &schema::Param) -> Value {
    json!({
        "name": p.name,
        "ty": p.ty,
        "inputKind": input_kind_str(input_kind_of(&p.ty)),
        "actualType": actual_type(&p.ty),
    })
}

#[module]
impl SchemaApi {
    /// The schema layer number shown in the header (`233`).
    pub fn layer() -> u32 {
        schema::LAYER
    }

    /// The sorted method, constructor and type name lists of the home
    /// page columns, as JSON `{"methods":[…]}`.
    pub fn catalog() -> String {
        let s = schema();
        let mut methods = s.method_names().to_vec();
        methods.sort();
        let mut constructors = s.predicate_names().to_vec();
        constructors.sort();
        let mut types = s.type_names().to_vec();
        types.sort();
        json!({
            "methods": methods,
            "constructors": constructors,
            "types": types,
        })
        .to_string()
    }

    /// Searches the schema (case-insensitive substring, prefix matches
    /// first), capped at 50 results, as JSON `[{"kind","name"}]`. An
    /// empty term returns `[]`.
    pub fn search(term: String) -> String {
        if term.is_empty() {
            return "[]".to_string();
        }
        let mut results = schema().search(&term);
        results.truncate(50);
        let items: Vec<Value> = results
            .into_iter()
            .map(|r| json!({ "kind": kind_str(r.kind), "name": r.name }))
            .collect();
        Value::Array(items).to_string()
    }

    /// A random method name for the hero search placeholder.
    pub fn random_method_name() -> String {
        use rand::seq::IndexedRandom;
        schema()
            .method_names()
            .choose(&mut rand::rng())
            .cloned()
            .unwrap_or_default()
    }

    /// Detail-page metadata for `kind` (`method`, `constructor`, `type`)
    /// and `name`, as JSON. Unknown targets return `{"found":false,…}`.
    pub fn detail(kind: String, name: String) -> String {
        let s = schema();
        let payload = match kind.as_str() {
            "method" => match s.find_method(&name) {
                Some(m) => json!({
                    "found": true,
                    "kind": "method",
                    "name": m.method,
                    "title": format!("{}#{}", m.method, to_hex(m.id)),
                    "params": m.params.iter().map(param_json).collect::<Vec<_>>(),
                    "resultType": m.ty,
                    "resultTypeActual": actual_type(&m.ty),
                    "doc": s.doc("methods", &m.method),
                    "tableTitle": "Parameters",
                    "returnsWord": "Returns",
                    "emptyText": "This method has no fields.",
                    "constructors": [],
                }),
                None => empty_detail("method", &name),
            },
            "constructor" => match s.find_constructor(&name) {
                Some(c) => json!({
                    "found": true,
                    "kind": "constructor",
                    "name": c.predicate,
                    "title": format!("{}#{}", c.predicate, to_hex(c.id)),
                    "params": c.params.iter().map(param_json).collect::<Vec<_>>(),
                    "resultType": c.ty,
                    "resultTypeActual": actual_type(&c.ty),
                    "doc": s.doc("constructors", &c.predicate),
                    "tableTitle": "Fields",
                    "returnsWord": "Constructs",
                    "emptyText": "This constructor has no fields.",
                    "constructors": [],
                }),
                None => empty_detail("constructor", &name),
            },
            "type" => match s.find_type(&name) {
                Some(t) => json!({
                    "found": true,
                    "kind": "type",
                    "name": t.name,
                    "title": t.name,
                    "params": [],
                    "resultType": "",
                    "resultTypeActual": "",
                    "doc": "",
                    "tableTitle": "",
                    "returnsWord": "",
                    "emptyText": "",
                    "constructors": t.constructors,
                }),
                None => empty_detail("type", &name),
            },
            _ => empty_detail(&kind, &name),
        };
        payload.to_string()
    }

    /// Builds the formatted playground JSON for a method or constructor.
    /// `values_json` is `{"texts":{…},"bools":{…}}`; returns `{}` for
    /// unknown targets.
    pub fn example(kind: String, name: String, values_json: String) -> String {
        let kind = match kind.as_str() {
            "method" => Kind::Method,
            "constructor" => Kind::Constructor,
            _ => return "{}".to_string(),
        };
        let s = schema();
        let params = match kind {
            Kind::Method => s.find_method(&name).map(|m| m.params.as_slice()),
            Kind::Constructor => s.find_constructor(&name).map(|c| c.params.as_slice()),
            Kind::Type => None,
        };
        let Some(params) = params else {
            return "{}".to_string();
        };
        let values: ExampleValues = serde_json::from_str(&values_json).unwrap_or_default();
        build_example(kind, &name, params, &values.texts, &values.bools)
    }

    /// The window title for a route: `"<name> // TL-Schema Explorer"` for
    /// known detail targets, otherwise `"TL-Schema Explorer"`.
    pub fn route_title(kind: String, name: String) -> String {
        if name.is_empty() {
            return "TL-Schema Explorer".to_string();
        }
        let s = schema();
        let known = match kind.as_str() {
            "method" => s.find_method(&name).is_some(),
            "constructor" => s.find_constructor(&name).is_some(),
            "type" => s.find_type(&name).is_some(),
            _ => false,
        };
        if known {
            format!("{} // TL-Schema Explorer", name)
        } else {
            "TL-Schema Explorer".to_string()
        }
    }

    /// Parses Markdown documentation and returns its block AST as JSON.
    pub fn markdown(md: String) -> String {
        markdown::render_ast_json(&md)
    }

    /// Opens the system save dialog for `schema.json` or `schema.tl`,
    /// writing the embedded file to the chosen path and returning it
    /// (`null` when cancelled).
    pub async fn save_schema(name: String) -> Result<Option<String>, String> {
        let (data, ext): (&[u8], &str) = match name.as_str() {
            "schema.json" => (schema::SCHEMA_JSON.as_bytes(), "json"),
            "schema.tl" => (schema::SCHEMA_TL.as_bytes(), "tl"),
            _ => return Err(format!("unknown schema file: {name}")),
        };
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let dialog = SaveDialog::new()
            .file_name(name.clone())
            .title(format!("Save {name}"))
            .button_label("Save")
            .filter(FileFilter::new(name.clone(), [ext]))
            .directory(home);
        let Some(path) = pick_save_path(dialog)
            .await
            .map_err(|e| format!("save dialog failed: {e}"))?
        else {
            return Ok(None);
        };
        let path = append_extension(path, ext);
        std::fs::write(&path, data).map_err(|e| format!("write {}: {e}", path.display()))?;
        Ok(Some(path.to_string_lossy().into_owned()))
    }
}

#[derive(Deserialize, Default)]
struct ExampleValues {
    #[serde(default)]
    texts: HashMap<String, String>,
    #[serde(default)]
    bools: HashMap<String, bool>,
}

/// Appends the schema file's extension when the chosen path has none,
/// as the dialog's extension filter expects.
fn append_extension(path: PathBuf, ext: &str) -> PathBuf {
    if path.extension().is_some() {
        return path;
    }
    let mut name = path.into_os_string();
    name.push(".");
    name.push(ext);
    PathBuf::from(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_extension_only_when_missing() {
        assert_eq!(
            append_extension(PathBuf::from("/tmp/schema"), "json"),
            PathBuf::from("/tmp/schema.json")
        );
        assert_eq!(
            append_extension(PathBuf::from("/tmp/out.tl"), "json"),
            PathBuf::from("/tmp/out.tl")
        );
    }

    #[test]
    fn detail_real_schema() {
        let v: Value = serde_json::from_str(&SchemaApi::detail(
            "method".to_string(),
            "help.getConfig".to_string(),
        ))
        .unwrap();
        assert_eq!(v["found"], true);
        assert_eq!(v["kind"], "method");
        assert!(v["title"].as_str().unwrap().starts_with("help.getConfig#"));
        assert_eq!(v["tableTitle"], "Parameters");
        assert_eq!(v["returnsWord"], "Returns");
        assert_eq!(v["emptyText"], "This method has no fields.");

        let v: Value = serde_json::from_str(&SchemaApi::detail(
            "constructor".to_string(),
            "message".to_string(),
        ))
        .unwrap();
        assert_eq!(v["found"], true);
        assert_eq!(v["kind"], "constructor");
        assert_eq!(v["tableTitle"], "Fields");
        assert_eq!(v["returnsWord"], "Constructs");
        assert_eq!(v["emptyText"], "This constructor has no fields.");
        assert!(v["params"].as_array().unwrap().len() > 5);

        let v: Value =
            serde_json::from_str(&SchemaApi::detail("type".to_string(), "Update".to_string()))
                .unwrap();
        assert_eq!(v["found"], true);
        assert_eq!(v["kind"], "type");
        assert_eq!(v["title"], "Update");
        assert!(v["constructors"].as_array().unwrap().len() >= 10);

        let v: Value =
            serde_json::from_str(&SchemaApi::detail("method".to_string(), "nope".to_string()))
                .unwrap();
        assert_eq!(v["found"], false);
    }

    #[test]
    fn search_and_catalog() {
        let empty = SchemaApi::search(String::new());
        assert_eq!(empty, "[]");
        let v: Value = serde_json::from_str(&SchemaApi::search("sendMessage".to_string())).unwrap();
        let items = v.as_array().unwrap();
        assert!(!items.is_empty() && items.len() <= 50);
        assert!(
            items
                .iter()
                .any(|i| i["name"] == "messages.sendMessage" && i["kind"] == "method")
        );

        let v: Value = serde_json::from_str(&SchemaApi::catalog()).unwrap();
        let methods = v["methods"].as_array().unwrap();
        assert!(methods.len() >= 800);
        let mut sorted = methods.clone();
        sorted.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
        assert_eq!(methods, &sorted);
        assert!(SchemaApi::layer() >= 200);
    }

    #[test]
    fn route_titles() {
        assert_eq!(
            SchemaApi::route_title("home".into(), "".into()),
            "TL-Schema Explorer"
        );
        assert_eq!(
            SchemaApi::route_title("method".into(), "help.getConfig".into()),
            "help.getConfig // TL-Schema Explorer"
        );
        assert_eq!(
            SchemaApi::route_title("type".into(), "Update".into()),
            "Update // TL-Schema Explorer"
        );
        assert_eq!(
            SchemaApi::route_title("type".into(), "NoSuchType".into()),
            "TL-Schema Explorer"
        );
    }

    #[test]
    fn example_bridge() {
        let values = json!({
            "texts": {"data": "aGk=", "n": "42"},
            "bools": {}
        })
        .to_string();
        let out = SchemaApi::example("method".into(), "testMethod".into(), values);
        // testMethod is only in the fixture; real schema has no such
        // method, so the bridge returns {}.
        assert_eq!(out, "{}");

        let values = json!({"texts": {}, "bools": {}}).to_string();
        let out = SchemaApi::example("constructor".into(), "message".into(), values);
        assert!(out.starts_with("{\n  \"_\": \"message\""));
    }
}
