use std::collections::HashMap;

use base64::Engine as _;

use super::Param;
use super::search::Kind;

/// Classifies a parameter's input widget, mirroring the htmlType filter
/// of the original frontend.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InputKind {
    /// No input control ("hidden").
    None,
    /// Text input.
    Text,
    /// Check box.
    Checkbox,
    /// Number input.
    Number,
}

/// Maps a parameter type to its input kind (htmlType filter).
pub fn input_kind_of(t: &str) -> InputKind {
    let lt = t.to_lowercase();
    if lt.contains("int") || lt.contains("long") || t == "#" || lt.contains("double") {
        return InputKind::Number;
    }
    if lt.contains("bool") || lt.contains("true") || lt.contains("false") {
        return InputKind::Checkbox;
    }
    if lt.contains("string") || lt.contains("bytes") {
        return InputKind::Text;
    }
    InputKind::None
}

/// Resolves a parameter type to the type page it links to, mirroring
/// the actualType filter: Vector<X> → X, "#" → uint, flags.N?T → T.
pub fn actual_type(t: &str) -> String {
    if t.contains("Vector<") {
        let lower = t.to_lowercase();
        if let Some(i) = lower.find("vector<") {
            let rest = &t[i + "vector<".len()..];
            if let Some(j) = rest.rfind('>') {
                return rest[..j].to_string();
            }
        }
    }
    if t == "#" {
        return "uint".to_string();
    }
    if t.starts_with("flags")
        && let Some(i) = t.find('?')
    {
        return t[i + 1..].to_string();
    }
    t.to_string()
}

// Playground value kinds.
#[derive(Clone, Debug)]
enum Pv {
    Null,
    Number(f64),
    Str(String),
    Bool(bool),
    IntArray(Vec<i32>),
    Binary(String),
}

/// Builds the playground JSON object exactly the way the original
/// updatePlayground functions did, including their quirks: the flags
/// field is ORed with the bit *index* (not 1<<index) and reset to 0 by
/// any unset flags.N parameter; a numeric 0 falls through `|| null`;
/// constructor bytes become UTF-16 code units while method bytes are
/// base64-decoded.
#[derive(Default)]
struct Playground {
    entries: Vec<(String, Pv)>,
    index: HashMap<String, usize>,
}

impl Playground {
    fn new() -> Self {
        Playground::default()
    }

    fn set(&mut self, key: &str, v: Pv) {
        if let Some(&i) = self.index.get(key) {
            self.entries[i].1 = v;
            return;
        }
        self.index.insert(key.to_string(), self.entries.len());
        self.entries.push((key.to_string(), v));
    }

    /// Reads the current numeric value of key (null → 0).
    fn number_value(&self, key: &str) -> f64 {
        match self.index.get(key) {
            Some(&i) => match &self.entries[i].1 {
                Pv::Number(n) => *n,
                _ => 0.0,
            },
            None => 0.0,
        }
    }

    fn marshal_indent(&self) -> String {
        if self.entries.is_empty() {
            return "{}".to_string();
        }
        let mut b = String::from("{\n");
        let last = self.entries.len() - 1;
        for (i, (key, val)) in self.entries.iter().enumerate() {
            b.push_str("  ");
            b.push_str(&quote_json(key));
            b.push_str(": ");
            b.push_str(&val.to_json());
            if i != last {
                b.push(',');
            }
            b.push('\n');
        }
        b.push('}');
        b
    }
}

impl Pv {
    fn to_json(&self) -> String {
        match self {
            Pv::Null => "null".to_string(),
            Pv::Number(n) => marshal_float(*n),
            Pv::Str(s) => quote_json(s),
            Pv::Bool(b) => if *b { "true" } else { "false" }.to_string(),
            Pv::IntArray(arr) => {
                if arr.is_empty() {
                    return "[]".to_string();
                }
                let mut b = String::from("[\n");
                let last = arr.len() - 1;
                for (i, n) in arr.iter().enumerate() {
                    b.push_str("    ");
                    b.push_str(&marshal_float(*n as f64));
                    if i != last {
                        b.push(',');
                    }
                    b.push('\n');
                }
                b.push_str("  ]");
                b
            }
            Pv::Binary(s) => quote_json(s),
        }
    }
}

/// Encodes s as a JSON string the way JSON.stringify does.
fn quote_json(s: &str) -> String {
    serde_json::to_string(s).expect("string always encodes")
}

/// Formats a float the way Go's json.Marshal / JS JSON.stringify do for
/// the values this playground produces: integers render without a
/// fraction part, others use the shortest round-trip form.
fn marshal_float(f: f64) -> String {
    let abs = f.abs();
    if abs < 1e21 {
        if f.fract() == 0.0 {
            format!("{:.0}", f)
        } else {
            format!("{:?}", f)
        }
    } else {
        format!("{:e}", f)
    }
}

/// Reports whether the input value for param counts as truthy in
/// JavaScript, as the flags check `if (vals[param.name])` saw it.
fn truthy(
    p: &Param,
    text_vals: &HashMap<String, String>,
    bool_vals: &HashMap<String, bool>,
) -> bool {
    let text = |p: &Param| text_vals.get(&p.name).map(|s| s.as_str()).unwrap_or("");
    match input_kind_of(&p.ty) {
        InputKind::Checkbox => bool_vals.get(&p.name).copied().unwrap_or(false),
        InputKind::Number => match parse_number(text(p)) {
            Ok(n) => n != 0.0,
            Err(_) => false,
        },
        InputKind::Text => !text(p).is_empty(),
        InputKind::None => false,
    }
}

fn parse_number(s: &str) -> Result<f64, ()> {
    let s = s.trim();
    if s.is_empty() {
        return Err(());
    }
    s.parse::<f64>().map_err(|_| ())
}

fn assign_value(
    p: &mut Playground,
    param: &Param,
    text_vals: &HashMap<String, String>,
    bool_vals: &HashMap<String, bool>,
) {
    let text = text_vals.get(&param.name).map(|s| s.as_str()).unwrap_or("");
    match input_kind_of(&param.ty) {
        InputKind::Number => match parse_number(text) {
            Ok(n) if n != 0.0 => p.set(&param.name, Pv::Number(n)),
            _ => p.set(&param.name, Pv::Null),
        },
        InputKind::Checkbox => {
            if bool_vals.get(&param.name).copied().unwrap_or(false) {
                p.set(&param.name, Pv::Bool(true));
            } else {
                p.set(&param.name, Pv::Null);
            }
        }
        InputKind::Text => {
            if !text.is_empty() {
                p.set(&param.name, Pv::Str(text.to_string()));
            } else {
                p.set(&param.name, Pv::Null);
            }
        }
        InputKind::None => p.set(&param.name, Pv::Null),
    }
}

/// Extracts the bit index from a "flags.N?T" type, as
/// /flags\.([0-9]+)/g did.
fn flag_bit(t: &str) -> Option<i64> {
    let rest = t.strip_prefix("flags.")?;
    let digits_len = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits_len == 0 {
        return None;
    }
    rest[..digits_len].parse::<i64>().ok()
}

/// Renders the playground JSON for a constructor or method,
/// byte-for-byte matching JSON.stringify(example, null, 2) of the web
/// app. kind is Kind::Constructor or Kind::Method; name is the
/// predicate or method name; text_vals and bool_vals hold the current
/// input values.
pub fn build_example(
    kind: Kind,
    name: &str,
    params: &[Param],
    text_vals: &HashMap<String, String>,
    bool_vals: &HashMap<String, bool>,
) -> String {
    let mut p = Playground::new();
    let is_constructor = kind == Kind::Constructor;

    if is_constructor {
        p.set("_", Pv::Str(name.to_string()));
    }
    for param in params {
        // flags.N?T parameters fold into the flags field first. Any
        // unset flags.N parameter resets flags to 0 (web quirk).
        if param.ty.starts_with("flags.") {
            match flag_bit(&param.ty) {
                Some(bit) if truthy(param, text_vals, bool_vals) => {
                    let cur = p.number_value("flags") as i64;
                    p.set("flags", Pv::Number((cur | bit) as f64));
                }
                _ => p.set("flags", Pv::Number(0.0)),
            }
        }
        if param.ty == "Bool" {
            p.set(
                &param.name,
                Pv::Bool(bool_vals.get(&param.name).copied().unwrap_or(false)),
            );
        } else if param.ty == "bytes" {
            let text = text_vals.get(&param.name).map(|s| s.as_str()).unwrap_or("");
            if is_constructor {
                // (v||"").split("").map(charCodeAt): UTF-16 code units;
                // an empty value stays an empty array (truthy in JS).
                let units: Vec<i32> = text.encode_utf16().map(|u| u as i32).collect();
                p.set(&param.name, Pv::IntArray(units));
            } else {
                // atob(v||'') || false: empty or invalid → false.
                match base64::engine::general_purpose::STANDARD.decode(text) {
                    Ok(raw) if !raw.is_empty() => {
                        let s = String::from_utf8_lossy(&raw).into_owned();
                        p.set(&param.name, Pv::Binary(s));
                    }
                    _ => p.set(&param.name, Pv::Bool(false)),
                }
            }
        } else {
            assign_value(&mut p, param, text_vals, bool_vals);
        }
    }
    p.marshal_indent()
}
