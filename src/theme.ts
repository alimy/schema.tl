import type { Kind } from "./native";

// Colors from legacy/css/styles.css (Go internal/uiapp/styles.go).
export const COL_TOPBAR = "#2CA5E0"; // header and hero background
export const COL_BG = "#F5F5F5"; // page background
export const COL_TEXT = "#212121"; // body text
export const COL_LINK = "#1E88E5"; // links
export const COL_BORDER = "#BDBDBD"; // table cell borders
export const COL_SELECTED = "#E0E0E0"; // selected typeahead row
export const COL_HEADING = "#424242"; // listing column headings
export const COL_WHITE = "#FFFFFF";
export const COL_BLACK = "#000000";

export const COL_CONSTRUCTOR = "#EF5350"; // C badge
export const COL_METHOD = "#66BB6A"; // M badge
export const COL_TYPE = "#29B6F6"; // T badge

// Playground code block: a white card with the Visual Studio 2015 light
// palette for the syntax colors.
export const COL_CODE_BG = "#FFFFFF";
export const COL_CODE_KEY = "#0451A5"; // JSON keys, dark blue
export const COL_CODE_STR = "#A31515"; // strings, dark red
export const COL_CODE_NUM = "#098658"; // numbers, dark green
export const COL_CODE_LIT = "#0000FF"; // true/false/null, blue
export const COL_CODE_TEXT = "#1E1E1E"; // punctuation and plain text

// The white washes of the title-bar navigation buttons on hover/press.
export const NAV_HOVER = "#FFFFFF26";
export const NAV_ACTIVE = "#FFFFFF40";

// The circular close button's red hover/press.
export const COL_CLOSE_HOVER = "#E8112D";
export const COL_CLOSE_ACTIVE = "#C42B1C";

// GPUI checkbox primary color.
export const COL_PRIMARY = "#4F46E5";

export const FONT_MONO = "Fira Mono";

// The shadows of the hero input and the typeahead, as GPUI held them
// (styles.go's 0 3px 6px rgba(0,0,0,.16), 0 3px 6px / 0 4px 3px rgba(0,0,0,.23)).
export const HERO_INPUT_SHADOW = [
  { x: 0, y: 3, blur: 6, color: "#00000029" },
  { x: 0, y: 3, blur: 6, color: "#0000003B" },
];

export const TYPEAHEAD_SHADOW = [
  { x: 0, y: 3, blur: 6, color: "#00000029" },
  { x: 0, y: 4, blur: 3, color: "#0000003B" },
];

export function badgeColor(kind: Kind): string {
  switch (kind) {
    case "method":
      return COL_METHOD;
    case "constructor":
      return COL_CONSTRUCTOR;
    case "type":
      return COL_TYPE;
  }
}

export function badgeLetter(kind: Kind): string {
  switch (kind) {
    case "method":
      return "M";
    case "constructor":
      return "C";
    case "type":
      return "T";
  }
}
