use gpui_kit::*;

// Colors from legacy/css/styles.css (Go internal/uiapp/styles.go).
pub const COL_TOPBAR: u32 = 0x2CA5E0; // header and hero background
pub const COL_BG: u32 = 0xF5F5F5; // page background
pub const COL_TEXT: u32 = 0x212121; // body text
pub const COL_LINK: u32 = 0x1E88E5; // links
pub const COL_BORDER: u32 = 0xBDBDBD; // table cell borders
pub const COL_SELECTED: u32 = 0xE0E0E0; // selected typeahead row
pub const COL_HEADING: u32 = 0x424242; // listing column headings
pub const COL_WHITE: u32 = 0xFFFFFF;
pub const COL_BLACK: u32 = 0x000000;

pub const COL_CONSTRUCTOR: u32 = 0xEF5350; // C badge
pub const COL_METHOD: u32 = 0x66BB6A; // M badge
pub const COL_TYPE: u32 = 0x29B6F6; // T badge

// Playground code block: a white card like the rest of the page, with
// the Visual Studio 2015 light palette for the syntax colors.
pub const COL_CODE_BG: u32 = 0xFFFFFF;
pub const COL_CODE_KEY: u32 = 0x0451A5; // JSON keys, dark blue
pub const COL_CODE_STR: u32 = 0xA31515; // strings, dark red
pub const COL_CODE_NUM: u32 = 0x098658; // numbers, dark green
pub const COL_CODE_LIT: u32 = 0x0000FF; // true/false/null, blue
pub const COL_CODE_TEXT: u32 = 0x1E1E1E; // punctuation and plain text

fn box_shadow(x: f32, y: f32, blur: f32, spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(x), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset: false,
    }
}

// The shadows of the hero input and the typeahead, as styles.go:
// "0 3px 6px rgba(0,0,0,.16), 0 3px 6px rgba(0,0,0,.23)" (the typeahead's
// second shadow is "0 4px 3px" instead).
pub fn hero_input_shadow() -> Vec<BoxShadow> {
    vec![
        box_shadow(0., 3., 6., 0., rgba(0x00000029).into()),
        box_shadow(0., 3., 6., 0., rgba(0x0000003B).into()),
    ]
}

pub fn typeahead_shadow() -> Vec<BoxShadow> {
    vec![
        box_shadow(0., 3., 6., 0., rgba(0x00000029).into()),
        box_shadow(0., 4., 3., 0., rgba(0x0000003B).into()),
    ]
}

// The white washes of the title-bar navigation buttons on hover/press.
pub fn nav_hover() -> Hsla {
    rgba(0xFFFFFF26).into()
}

pub fn nav_active() -> Hsla {
    rgba(0xFFFFFF40).into()
}

// The circular close button's red hover/press, as the built-in window
// control's danger colors.
pub const COL_CLOSE_HOVER: u32 = 0xE8112D;
pub const COL_CLOSE_ACTIVE: u32 = 0xC42B1C;

// Fonts the web app asked for.
pub const FONT_MONO: &str = "Fira Mono";

/// A theme color as an Hsla, for style attributes.
pub fn color(hex: u32) -> Hsla {
    rgb(hex).into()
}

// Kind colors and letters.
pub fn badge_color(kind: crate::schema::search::Kind) -> Hsla {
    use crate::schema::search::Kind;
    match kind {
        Kind::Method => rgb(COL_METHOD).into(),
        Kind::Type => rgb(COL_TYPE).into(),
        Kind::Constructor => rgb(COL_CONSTRUCTOR).into(),
    }
}

pub fn badge_letter(kind: crate::schema::search::Kind) -> &'static str {
    use crate::schema::search::Kind;
    match kind {
        Kind::Method => "M",
        Kind::Type => "T",
        Kind::Constructor => "C",
    }
}

/// The colored kind square (C, M or T) the web app drew with CSS
/// ::before pseudo-elements: box×box px with a font-size letter. The
/// parent row centers it beside its text.
pub fn badge(kind: crate::schema::search::Kind, box_size: f32, font: f32) -> impl IntoElement {
    div()
        .w(px(box_size))
        .h(px(box_size))
        .rounded(px(3.))
        .bg(badge_color(kind))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .text_size(px(font))
        .text_color(rgb(COL_WHITE))
        .child(badge_letter(kind))
}
