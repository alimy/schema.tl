pub mod playground;
pub mod search;

#[cfg(test)]
mod schema_test;

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use anyhow::{Context, Result, anyhow};
use serde::Deserialize;

use crate::docs_embed;

/// The schema layer version. schema.json carries no layer field; this
/// mirrors LAYER_NUMBER from the original js/schema.js (layer 233).
/// Update it whenever resources/schema.json is refreshed.
pub const LAYER: u32 = 233;

/// The embedded `schema.json` source.
pub const SCHEMA_JSON: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../resources/schema.json"
));

/// The embedded `schema.tl` source.
pub const SCHEMA_TL: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../resources/schema.tl"
));

/// A single parameter of a constructor or method.
#[derive(Deserialize, Clone, Debug)]
pub struct Param {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: String,
}

/// One TL constructor.
#[derive(Deserialize, Clone, Debug)]
pub struct Constructor {
    pub id: i64,
    pub predicate: String,
    #[serde(default)]
    pub params: Vec<Param>,
    #[serde(rename = "type")]
    pub ty: String,
}

/// One TL method.
#[derive(Deserialize, Clone, Debug)]
pub struct Method {
    pub id: i64,
    pub method: String,
    #[serde(default)]
    pub params: Vec<Param>,
    #[serde(rename = "type")]
    pub ty: String,
}

/// Groups the constructors that build one TL type, in the order the
/// original app aggregated them (legacy/js/app.js).
#[derive(Clone, Debug)]
pub struct TypeEntry {
    pub name: String,
    /// Predicates, in schema order.
    pub constructors: Vec<String>,
}

/// Source of the Markdown documentation tree.
pub trait DocSource: Send + Sync {
    /// Reads `methods/<name>.md` or `constructors/<name>.md`; returns
    /// None when the file is missing.
    fn read_doc(&self, path: &str) -> Option<String>;
}

/// Docs served from the embedded `docs/` tree.
pub struct EmbeddedDocs;

impl DocSource for EmbeddedDocs {
    fn read_doc(&self, path: &str) -> Option<String> {
        docs_embed::DOCS
            .get_file(path)
            .map(|f| String::from_utf8_lossy(f.contents()).into_owned())
    }
}

#[derive(Deserialize)]
struct SchemaJson {
    constructors: Vec<Constructor>,
    methods: Vec<Method>,
}

/// The loaded TL schema with lookup indexes.
pub struct Schema {
    pub methods: Vec<Method>,
    pub constructors: Vec<Constructor>,
    pub types: Vec<TypeEntry>,

    by_method: HashMap<String, usize>,
    by_predicate: HashMap<String, usize>,
    by_type: HashMap<String, usize>,
    method_names: Vec<String>,
    pred_names: Vec<String>,
    type_names: Vec<String>,
    docs: Box<dyn DocSource>,
}

impl Schema {
    /// Parses schema.json content and indexes it. `docs` provides the
    /// documentation tree (methods/<name>.md, constructors/<name>.md).
    pub fn load(json: &str, docs: Box<dyn DocSource>) -> Result<Self> {
        let data: SchemaJson = serde_json::from_str(json).context("parse schema.json")?;

        let mut s = Schema {
            methods: data.methods,
            constructors: data.constructors,
            types: Vec::new(),
            by_method: HashMap::new(),
            by_predicate: HashMap::new(),
            by_type: HashMap::new(),
            method_names: Vec::new(),
            pred_names: Vec::new(),
            type_names: Vec::new(),
            docs,
        };

        for (i, m) in s.methods.iter().enumerate() {
            s.by_method.insert(m.method.clone(), i);
            s.method_names.push(m.method.clone());
        }
        for (i, c) in s.constructors.iter().enumerate() {
            s.by_predicate.insert(c.predicate.clone(), i);
            s.pred_names.push(c.predicate.clone());
            // Aggregate types exactly as the web app did: first
            // constructor of a type creates the entry, later ones append
            // their predicate.
            if let Some(&ti) = s.by_type.get(&c.ty) {
                s.types[ti].constructors.push(c.predicate.clone());
            } else {
                s.by_type.insert(c.ty.clone(), s.types.len());
                s.types.push(TypeEntry {
                    name: c.ty.clone(),
                    constructors: vec![c.predicate.clone()],
                });
            }
        }
        for t in &s.types {
            s.type_names.push(t.name.clone());
        }
        Ok(s)
    }

    /// Returns the method with the given name.
    pub fn find_method(&self, name: &str) -> Option<&Method> {
        self.by_method.get(name).map(|&i| &self.methods[i])
    }

    /// Returns the constructor with the given predicate.
    pub fn find_constructor(&self, predicate: &str) -> Option<&Constructor> {
        self.by_predicate
            .get(predicate)
            .map(|&i| &self.constructors[i])
    }

    /// Returns the type with the given name.
    pub fn find_type(&self, name: &str) -> Option<&TypeEntry> {
        self.by_type.get(name).map(|&i| &self.types[i])
    }

    /// Every method name, in schema order.
    pub fn method_names(&self) -> &[String] {
        &self.method_names
    }

    /// Every constructor predicate, in schema order.
    pub fn predicate_names(&self) -> &[String] {
        &self.pred_names
    }

    /// Every type name, in schema order.
    pub fn type_names(&self) -> &[String] {
        &self.type_names
    }

    /// Returns the Markdown documentation for a constructor or method,
    /// or "" when the file is missing or empty.
    pub fn doc(&self, kind: &str, name: &str) -> String {
        let path = format!("{}/{}.md", kind, name);
        self.docs.read_doc(&path).unwrap_or_default()
    }
}

/// Formats a constructor/method id as lowercase hexadecimal, the way the
/// web app's toHex filter did (negative values wrap around 2^32).
pub fn to_hex(id: i64) -> String {
    format!("{:x}", id as u32)
}

/// Loads the embedded resources/schema.json, caching the parsed schema
/// for the lifetime of the process.
pub fn load_embedded() -> Result<Arc<Schema>> {
    static EMBEDDED: OnceLock<Arc<Schema>> = OnceLock::new();
    if let Some(schema) = EMBEDDED.get() {
        return Ok(Arc::clone(schema));
    }
    let schema = Arc::new(
        Schema::load(SCHEMA_JSON, Box::new(EmbeddedDocs))
            .map_err(|e| anyhow!("load embedded schema: {}", e))?,
    );
    match EMBEDDED.set(Arc::clone(&schema)) {
        Ok(()) => Ok(schema),
        Err(_) => Ok(EMBEDDED.get().map(Arc::clone).unwrap_or(schema)),
    }
}
