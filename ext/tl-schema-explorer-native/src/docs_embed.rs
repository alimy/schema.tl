use include_dir::{Dir, include_dir};

/// Embedded `docs/` tree holding the Markdown documentation for methods
/// and constructors (`methods/<name>.md`, `constructors/<name>.md`).
pub static DOCS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../../docs");
