import { openUrl, Text, View } from "nsh";
import { Tooltip } from "nsh/base";
import { badgeColor, badgeLetter, COL_BORDER, COL_WHITE } from "./theme";
import type { Kind } from "./native";

export const TOOLTIP_STYLE = {
  backgroundColor: "#1E1E1E",
  paddingHorizontal: 8,
  paddingVertical: 4,
  borderRadius: 6,
};

export function Tip(props: { label: string }) {
  return (
    <Tooltip style={TOOLTIP_STYLE}>
      <Text style={{ color: COL_WHITE, fontSize: 13, lineHeight: 18 }}>
        {props.label}
      </Text>
    </Tooltip>
  );
}

export function Badge(props: { kind: Kind; boxSize: number; fontSize: number }) {
  return (
    <View
      style={{
        width: props.boxSize,
        height: props.boxSize,
        borderRadius: 3,
        backgroundColor: badgeColor(props.kind),
        display: "flex",
        flexDirection: "row",
        alignItems: "center",
        justifyContent: "center",
        flexShrink: 0,
      }}
    >
      <Text
        style={{
          color: COL_WHITE,
          fontSize: props.fontSize,
          lineHeight: props.fontSize,
        }}
      >
        {badgeLetter(props.kind)}
      </Text>
    </View>
  );
}

export function openExternalUrl(url: string) {
  try {
    openUrl(url).catch(() => {});
  } catch {
    // Opening a URL is best-effort, as the old app's cx.open_url was.
  }
}

// Border colours of the unchecked checkbox box.
export const CHECKBOX_BORDER = COL_BORDER;
