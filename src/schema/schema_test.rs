use std::collections::HashMap;
use std::sync::Arc;

use super::playground::{InputKind, actual_type, build_example, input_kind_of};
use super::search::Kind;
use super::{DocSource, EmbeddedDocs, Param, Schema};

struct MapDocs(HashMap<String, String>);

impl DocSource for MapDocs {
    fn read_doc(&self, path: &str) -> Option<String> {
        self.0.get(path).cloned()
    }
}

fn fixture_json() -> String {
    r##"{
      "constructors": [
        {"id": 123456, "predicate": "peerUser", "params": [{"name": "user_id", "type": "int53"}], "type": "Peer"},
        {"id": -1936178365, "predicate": "peerChannel", "params": [{"name": "channel_id", "type": "int53"}], "type": "Peer"},
        {"id": 1, "predicate": "boolTrue", "params": [], "type": "Bool"},
        {"id": 2, "predicate": "boolFalse", "params": [], "type": "Bool"},
        {"id": 3, "predicate": "photoEmpty", "params": [], "type": "Photo"},
        {"id": 4, "predicate": "testFlags", "params": [
          {"name": "flags", "type": "#"},
          {"name": "test_m", "type": "flags.2?true"},
          {"name": "test_v", "type": "flags.3?Vector<string>"},
          {"name": "str", "type": "string"}
        ], "type": "TestFlags"},
        {"id": 5, "predicate": "testBytes", "params": [{"name": "bytes", "type": "bytes"}], "type": "TestBytes"},
        {"id": 6, "predicate": "testBool", "params": [{"name": "b", "type": "Bool"}], "type": "TestBool"}
      ],
      "methods": [
        {"id": 7, "method": "testMethod", "params": [
          {"name": "flags", "type": "#"},
          {"name": "f1", "type": "flags.1?string"},
          {"name": "data", "type": "bytes"},
          {"name": "n", "type": "int"}
        ], "type": "Vector<int>"}
      ]
    }"##
    .to_string()
}

fn fixture_docs() -> MapDocs {
    let mut docs = HashMap::new();
    docs.insert(
        "methods/testMethod.md".to_string(),
        "method doc".to_string(),
    );
    docs.insert(
        "constructors/peerUser.md".to_string(),
        "user doc".to_string(),
    );
    docs.insert("constructors/peerChannel.md".to_string(), String::new());
    MapDocs(docs)
}

fn load_fixture() -> Schema {
    Schema::load(&fixture_json(), Box::new(fixture_docs())).expect("load fixture")
}

#[test]
fn test_load_indexes() {
    let s = load_fixture();
    assert_eq!(s.methods.len(), 1);
    assert_eq!(s.constructors.len(), 8);

    let got = s.find_method("testMethod").expect("testMethod found");
    assert_eq!(got.ty, "Vector<int>");
    assert!(s.find_method("nope").is_none());

    let got = s.find_constructor("peerUser").expect("peerUser found");
    assert_eq!(got.ty, "Peer");

    // Types aggregated in constructor order.
    let want_types = [
        "Peer",
        "Bool",
        "Photo",
        "TestFlags",
        "TestBytes",
        "TestBool",
    ];
    assert_eq!(s.types.len(), want_types.len());
    for (i, name) in want_types.iter().enumerate() {
        assert_eq!(&s.types[i].name, name, "types[{}]", i);
    }
    let peer = s.find_type("Peer").expect("Peer type found");
    assert_eq!(peer.constructors, vec!["peerUser", "peerChannel"]);

    // Name lists.
    let names = s.method_names();
    assert_eq!(names.len(), 1);
    assert_eq!(names[0], "testMethod");
    let names = s.predicate_names();
    assert_eq!(names.len(), 8);
    assert_eq!(names[0], "peerUser");
    let names = s.type_names();
    assert_eq!(names.len(), 6);
    assert_eq!(names[0], "Peer");
}

#[test]
fn test_doc() {
    let s = load_fixture();
    assert_eq!(s.doc("methods", "testMethod"), "method doc");
    assert_eq!(s.doc("constructors", "peerUser"), "user doc");
    // Empty and missing files both read as "".
    assert_eq!(s.doc("constructors", "peerChannel"), "");
    assert_eq!(s.doc("constructors", "missing"), "");
}

#[test]
fn test_to_hex() {
    use super::to_hex;
    let cases: [(i64, &str); 4] = [
        (0, "0"),
        (123456, "1e240"),
        (-1936178365, "8c984343"), // wraps around 2^32, matches web filter
        (4294967295, "ffffffff"),
    ];
    for (id, want) in cases {
        assert_eq!(to_hex(id), want, "to_hex({})", id);
    }
}

#[test]
fn test_search() {
    let s = load_fixture();
    // Substring, case-insensitive, across all three kinds.
    let results = s.search("test");
    let mut methods = 0;
    let mut constructors = 0;
    for r in &results {
        match r.kind {
            Kind::Method => methods += 1,
            Kind::Constructor => constructors += 1,
            Kind::Type => {}
        }
    }
    assert_eq!(methods, 1, "Search(test) kinds, results: {:?}", results);
    assert_eq!(
        constructors, 3,
        "Search(test) kinds, results: {:?}",
        results
    );

    // Prefix matches must come first.
    let results = s.search("test");
    for i in 0..results.len().saturating_sub(1) {
        let ri = if results[i].name.to_lowercase().starts_with("test") {
            1
        } else {
            0
        };
        let rj = if results[i + 1].name.to_lowercase().starts_with("test") {
            1
        } else {
            0
        };
        assert!(ri >= rj, "prefix matches not ranked first: {:?}", results);
    }

    // No match.
    assert!(s.search("zzz").is_empty());

    // Prefix beats substring: "bool" matches boolTrue/boolFalse (prefix),
    // testBool (substring) and the Bool/TestBool types. Prefixes first,
    // then constructors before types in stable order.
    let results = s.search("bool");
    assert_eq!(results.len(), 5, "Search(bool) = {:?}", results);
    assert_eq!(results[0].kind, Kind::Constructor);
    assert_eq!(results[0].name, "boolTrue");
    assert_eq!(results[1].kind, Kind::Constructor);
    assert_eq!(results[1].name, "boolFalse");

    // Stable ties keep methods → constructors → types order.
    // "Peer" hits peerUser, peerChannel (constructors) and Peer (type).
    let results = s.search("peer");
    assert_eq!(results.len(), 3, "Search(peer) = {:?}", results);
    assert_eq!(results[0].kind, Kind::Constructor);
    assert_eq!(results[1].kind, Kind::Constructor);
    assert_eq!(results[2].kind, Kind::Type);

    // Empty term matches everything (JS "" is a substring of any string).
    assert_eq!(s.search("").len(), 15);
}

#[test]
fn test_input_kind_of() {
    let cases = [
        ("int", InputKind::Number),
        ("int53", InputKind::Number),
        ("long", InputKind::Number),
        ("#", InputKind::Number),
        ("double", InputKind::Number),
        ("Bool", InputKind::Checkbox),
        ("true", InputKind::Checkbox),
        ("flags.2?true", InputKind::Checkbox),
        ("string", InputKind::Text),
        ("bytes", InputKind::Text),
        ("flags.3?Vector<string>", InputKind::Text),
        ("flags.1?int", InputKind::Number),
        ("Vector<Peer>", InputKind::None), // custom types have no input
    ];
    for (typ, want) in cases {
        assert_eq!(input_kind_of(typ), want, "input_kind_of({:?})", typ);
    }
}

#[test]
fn test_actual_type() {
    let cases = [
        ("int", "int"),
        ("#", "uint"),
        ("Vector<int>", "int"),
        ("Vector<Vector<int>>", "Vector<int>"),
        ("flags.1?string", "string"),
        // The web app checks indexOf("Vector<") first, so a flags type
        // wrapping a vector resolves to the vector's inner type.
        ("flags.12?Vector<long>", "long"),
        ("flags.1?", ""),
        ("Bool", "Bool"),
    ];
    for (typ, want) in cases {
        assert_eq!(actual_type(typ), want, "actual_type({:?})", typ);
    }
}

fn no_vals() -> (HashMap<String, String>, HashMap<String, bool>) {
    (HashMap::new(), HashMap::new())
}

fn set_text(map: &mut HashMap<String, String>, key: &str, val: &str) {
    map.insert(key.to_string(), val.to_string());
}

fn set_bool(map: &mut HashMap<String, bool>, key: &str, val: bool) {
    map.insert(key.to_string(), val);
}

#[test]
fn test_build_example_constructor_basics() {
    let s = load_fixture();
    let c = s.find_constructor("peerUser").unwrap();
    let (text, bools) = no_vals();
    let got = build_example(Kind::Constructor, &c.predicate, &c.params, &text, &bools);
    let want = r#"{
  "_": "peerUser",
  "user_id": null
}"#;
    assert_eq!(got, want);
}

#[test]
fn test_build_example_empty_constructor() {
    let (text, bools) = no_vals();
    let got = build_example(Kind::Constructor, "boolTrue", &[], &text, &bools);
    assert_eq!(
        got,
        r#"{
  "_": "boolTrue"
}"#
    );
    // Method without params renders as {}.
    let got = build_example(Kind::Method, "empty", &[], &text, &bools);
    assert_eq!(got, "{}");
}

#[test]
fn test_build_example_flags() {
    let s = load_fixture();
    let c = s.find_constructor("testFlags").unwrap();

    // Nothing set: every flags.N param resets flags to 0 (web quirk),
    // str stays null.
    let (text, bools) = no_vals();
    let got = build_example(Kind::Constructor, &c.predicate, &c.params, &text, &bools);
    let want = r#"{
  "_": "testFlags",
  "flags": 0,
  "test_m": null,
  "test_v": null,
  "str": null
}"#;
    assert_eq!(got, want, "flags unset");

    // test_m checked (flags.2?true) but the later flags.3 param (test_v)
    // is unset and resets flags to 0 — the web app's else branch runs for
    // every unset flags.N parameter, so a lone checked bit only survives
    // when no later flag follows it.
    let (mut text, mut bools) = no_vals();
    set_bool(&mut bools, "test_m", true);
    let got = build_example(Kind::Constructor, &c.predicate, &c.params, &text, &bools);
    let want = r#"{
  "_": "testFlags",
  "flags": 0,
  "test_m": true,
  "test_v": null,
  "str": null
}"#;
    assert_eq!(got, want, "flags.2 set");

    // Both flags set, str filled: flags accumulates 2 | 3 = 3, test_v
    // (Vector<string> with empty text) stays null but flags was still
    // set by the checkbox-less text truthiness check.
    set_text(&mut text, "str", "hi");
    set_text(&mut text, "test_v", "a");
    let got = build_example(Kind::Constructor, &c.predicate, &c.params, &text, &bools);
    let want = r#"{
  "_": "testFlags",
  "flags": 3,
  "test_m": true,
  "test_v": "a",
  "str": "hi"
}"#;
    assert_eq!(got, want, "flags 2|3");

    // A later unset flags.N resets flags back to 0 even when an earlier
    // one was set (the else branch of the web app).
    let (text2, mut bools2) = no_vals();
    set_bool(&mut bools2, "test_m", true); // flags.2 set...
    // ...but flags.3 (test_v) is unset → final flags = 0.
    let got = build_example(Kind::Constructor, &c.predicate, &c.params, &text2, &bools2);
    assert!(
        got.contains(r#""flags": 0"#),
        "later unset flag should reset flags to 0:\n{}",
        got
    );
}

#[test]
fn test_build_example_bytes_constructor() {
    let s = load_fixture();
    let c = s.find_constructor("testBytes").unwrap();
    // Constructor bytes: UTF-16 code units of the typed text; empty → [].
    let (mut text, bools) = no_vals();
    let got = build_example(Kind::Constructor, &c.predicate, &c.params, &text, &bools);
    let want = r#"{
  "_": "testBytes",
  "bytes": []
}"#;
    assert_eq!(got, want, "empty bytes");

    set_text(&mut text, "bytes", "hi");
    let got = build_example(Kind::Constructor, &c.predicate, &c.params, &text, &bools);
    let want = r#"{
  "_": "testBytes",
  "bytes": [
    104,
    105
  ]
}"#;
    assert_eq!(got, want, "bytes hi");
}

#[test]
fn test_build_example_bytes_method() {
    let s = load_fixture();
    let m = s.find_method("testMethod").unwrap();
    // Method bytes: base64-decoded ("aGk=" → "hi"); empty → false.
    // The unset flags.1 param sets flags to 0 (web quirk), not null.
    let (mut text, bools) = no_vals();
    let got = build_example(Kind::Method, &m.method, &m.params, &text, &bools);
    let want = r#"{
  "flags": 0,
  "f1": null,
  "data": false,
  "n": null
}"#;
    assert_eq!(got, want, "method defaults");

    set_text(&mut text, "data", "aGk=");
    set_text(&mut text, "n", "42");
    let got = build_example(Kind::Method, &m.method, &m.params, &text, &bools);
    let want = r#"{
  "flags": 0,
  "f1": null,
  "data": "hi",
  "n": 42
}"#;
    assert_eq!(got, want, "method values");

    // f1 set (flags.1?string): flags = 0 | 1 = 1.
    set_text(&mut text, "f1", "x");
    let got = build_example(Kind::Method, &m.method, &m.params, &text, &bools);
    assert!(
        got.contains(r#""flags": 1"#),
        "flags.1 should set flags to 1:\n{}",
        got
    );

    // Zero numeric input falls through || null.
    set_text(&mut text, "n", "0");
    let got = build_example(Kind::Method, &m.method, &m.params, &text, &bools);
    assert!(
        got.contains(r#""n": null"#),
        "n=0 should render null:\n{}",
        got
    );
}

#[test]
fn test_build_example_bool() {
    let s = load_fixture();
    let c = s.find_constructor("testBool").unwrap();
    let (text, mut bools) = no_vals();
    let got = build_example(Kind::Constructor, &c.predicate, &c.params, &text, &bools);
    let want = r#"{
  "_": "testBool",
  "b": false
}"#;
    assert_eq!(got, want, "Bool unset");
    set_bool(&mut bools, "b", true);
    let got = build_example(Kind::Constructor, &c.predicate, &c.params, &text, &bools);
    let want = r#"{
  "_": "testBool",
  "b": true
}"#;
    assert_eq!(got, want, "Bool set");
}

/// Smoke-tests the loader against the real embedded resources.
#[test]
fn test_load_real_schema() {
    let json = include_str!("../../resources/schema.json");
    let s = Schema::load(json, Box::new(EmbeddedDocs)).expect("load real schema");
    assert!(
        s.methods.len() >= 800 && s.constructors.len() >= 1500,
        "suspiciously small schema: {} methods, {} constructors",
        s.methods.len(),
        s.constructors.len()
    );
    // Spot checks against known schema entries.
    assert!(
        s.find_method("help.getConfig").is_some(),
        "help.getConfig not found"
    );
    let c = s.find_constructor("message").expect("message constructor");
    assert_eq!(c.ty, "Message");
    let ty = s.find_type("Update").expect("Update type");
    assert!(
        ty.constructors.len() >= 10,
        "Update constructors: {}",
        ty.constructors.len()
    );
    // Every type listed must resolve.
    for name in s.type_names() {
        assert!(
            s.find_type(name).is_some(),
            "listed type {:?} not found",
            name
        );
    }
    // Search smoke test.
    assert!(
        !s.search("sendMessage").is_empty(),
        "search(sendMessage) empty"
    );
    // Doc lookup.
    let _ = s.doc("methods", "help.getConfig");
    // Playground on a real constructor.
    let c = s.find_constructor("message").unwrap();
    let (text, bools) = no_vals();
    let got = build_example(Kind::Constructor, &c.predicate, &c.params, &text, &bools);
    assert!(!got.is_empty(), "empty playground output");
}

/// The embedded loader produces the same schema as loading the file
/// directly.
#[test]
fn test_load_embedded() {
    let s = super::load_embedded().expect("embedded schema");
    assert!(s.methods.len() >= 800);
    let _arc: Arc<Schema> = s;
}

/// `Param` deserializes with the `type` rename.
#[test]
fn test_param_deserialize() {
    let p: Param = serde_json::from_str(r#"{"name": "x", "type": "int"}"#).unwrap();
    assert_eq!(p.name, "x");
    assert_eq!(p.ty, "int");
}
