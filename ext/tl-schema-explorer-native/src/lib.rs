//! The app's Rust core, an nshm of its own (`nsh.json` `"dependencies"`):
//! the TL-schema loader, search, playground and Markdown parsing that
//! `App.tsx` imports from `tl-schema-explorer-native`.

mod api;
mod docs_embed;
mod markdown;
mod schema;

use nsh_core::prelude::*;

/// What the nshm exports to TSX, imported from `tl-schema-explorer-native`.
#[native_module("tl-schema-explorer-native")]
fn native(registry: &mut Registry) {
    registry.module::<api::SchemaApi>();
}
