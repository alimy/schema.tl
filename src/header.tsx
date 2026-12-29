import { computed, Image, platform, Text, View } from "nsh";
import type { Accessor } from "nsh";
import { isAvailable } from "nsh/desktop";
import type { WindowRef } from "nsh/desktop";
import { SchemaApi } from "tl-schema-explorer-native";
import cloudDownload from "../resources/img/ic_cloud_download_white_24px.svg";
import telegramPlane from "../resources/img/telegram-plane.png";
import { getLayer } from "./native";
import {
  COL_CLOSE_ACTIVE,
  COL_CLOSE_HOVER,
  COL_TOPBAR,
  COL_WHITE,
  NAV_ACTIVE,
  NAV_HOVER,
} from "./theme";
import { Tip } from "./widgets";

function downloadSchema(name: string) {
  try {
    const pending = SchemaApi.saveSchema(name);
    if (pending && typeof (pending as { catch?: (f: () => void) => unknown }).catch === "function") {
      (pending as Promise<string | null>).catch(() => {});
    }
  } catch {
    // A cancelled or failed save dialog is ignored, as the old export was.
  }
}

function HistoryButton(props: {
  testID: string;
  label: string;
  dir: "left" | "right";
  enabled: Accessor<boolean>;
  onPress: () => void;
}) {
  return (
    <View
      testID={props.testID}
      accessibilityLabel={props.label}
      role="button"
      disabled={!props.enabled()}
      tooltip={<Tip label={props.label} />}
      onPress={() => {
        if (props.enabled()) props.onPress();
      }}
      style={{
        width: 28,
        height: 28,
        borderRadius: 14,
        display: "flex",
        flexDirection: "row",
        alignItems: "center",
        justifyContent: "center",
        opacity: props.enabled() ? 1 : 0.5,
        cursor: props.enabled() ? "pointer" : "default",
      }}
      hoverStyle={{ backgroundColor: props.enabled() ? NAV_HOVER : undefined }}
      activeStyle={{ backgroundColor: props.enabled() ? NAV_ACTIVE : undefined }}
    >
      <View
        style={
          props.dir === "left"
            ? {
                width: 8,
                height: 8,
                borderLeftWidth: 2,
                borderBottomWidth: 2,
                borderColor: COL_WHITE,
                transform: "rotate(45deg)",
              }
            : {
                width: 8,
                height: 8,
                borderRightWidth: 2,
                borderTopWidth: 2,
                borderColor: COL_WHITE,
                transform: "rotate(45deg)",
              }
        }
      />
    </View>
  );
}

function Glyph(props: { kind: "minimize" | "maximize" | "restore" | "close" }) {
  return (
    <View
      style={{
        width: 14,
        height: 14,
        position: "relative",
        display: "flex",
        flexDirection: "row",
        alignItems: "center",
        justifyContent: "center",
      }}
    >
      {props.kind === "minimize" ? (
        <View style={{ width: 10, height: 1.5, backgroundColor: COL_WHITE }} />
      ) : null}
      {props.kind === "maximize" ? (
        <View
          style={{
            width: 10,
            height: 10,
            borderWidth: 1.5,
            borderColor: COL_WHITE,
          }}
        />
      ) : null}
      {props.kind === "restore" ? (
        <View
          style={{
            position: "absolute",
            top: 1,
            left: 1,
            width: 8,
            height: 8,
            borderWidth: 1.5,
            borderColor: COL_WHITE,
          }}
        />
      ) : null}
      {props.kind === "restore" ? (
        <View
          style={{
            position: "absolute",
            bottom: 1,
            right: 1,
            width: 8,
            height: 8,
            borderWidth: 1.5,
            borderColor: COL_WHITE,
            backgroundColor: COL_TOPBAR,
          }}
        />
      ) : null}
      {props.kind === "close" ? (
        <View
          style={{
            position: "absolute",
            top: 6.25,
            left: 0,
            width: 14,
            height: 1.5,
            backgroundColor: COL_WHITE,
            transform: "rotate(45deg)",
          }}
        />
      ) : null}
      {props.kind === "close" ? (
        <View
          style={{
            position: "absolute",
            top: 6.25,
            left: 0,
            width: 14,
            height: 1.5,
            backgroundColor: COL_WHITE,
            transform: "rotate(-45deg)",
          }}
        />
      ) : null}
    </View>
  );
}

function WindowButton(props: {
  testID: string;
  label: string;
  glyph: "minimize" | "maximize" | "restore" | "close";
  control: "minimize" | "maximize" | "close";
  onPress: () => void;
}) {
  const windows = platform.os === "windows" && isAvailable;
  const isClose = props.control === "close";
  return (
    <View
      testID={props.testID}
      accessibilityLabel={props.label}
      role="button"
      onPress={() => props.onPress()}
      desktop={windows ? { windowControl: props.control } : undefined}
      style={{
        width: 28,
        height: 28,
        borderRadius: 14,
        display: "flex",
        flexDirection: "row",
        alignItems: "center",
        justifyContent: "center",
        cursor: "pointer",
      }}
      hoverStyle={{ backgroundColor: isClose ? COL_CLOSE_HOVER : NAV_HOVER }}
      activeStyle={{ backgroundColor: isClose ? COL_CLOSE_ACTIVE : NAV_ACTIVE }}
    >
      <Glyph kind={props.glyph} />
    </View>
  );
}

export function Header(props: {
  win: WindowRef;
  canBack: Accessor<boolean>;
  canForward: Accessor<boolean>;
  onBack: () => void;
  onForward: () => void;
  onHome: () => void;
}) {
  const isMac = platform.os === "macos";
  const showControls =
    isAvailable && (platform.os === "linux" || platform.os === "windows");
  const layer = getLayer();
  const maximized = computed(() => {
    const state = props.win.state();
    return state !== null && state.mode === "maximized";
  });

  return (
    <View
      style={{
        width: "100%",
        flexShrink: 0,
        backgroundColor: COL_TOPBAR,
        display: "flex",
        flexDirection: "column",
      }}
    >
      <View
        style={{
          width: "100%",
          height: 34,
          flexShrink: 0,
          paddingLeft: isMac ? 80 : 12,
          backgroundColor: COL_TOPBAR,
          display: "flex",
          flexDirection: "row",
          alignItems: "center",
        }}
        desktop={{ windowDrag: true }}
      >
        <View
          style={{
            flex: 1,
            flexShrink: 0,
            height: "100%",
            display: "flex",
            flexDirection: "row",
            alignItems: "center",
            justifyContent: "space-between",
          }}
        >
          <View
            style={{
              display: "flex",
              flexDirection: "row",
              alignItems: "center",
              gap: 4,
            }}
          >
            <HistoryButton
              testID="back"
              label="Back"
              dir="left"
              enabled={props.canBack}
              onPress={props.onBack}
            />
            <HistoryButton
              testID="forward"
              label="Forward"
              dir="right"
              enabled={props.canForward}
              onPress={props.onForward}
            />
          </View>
          {showControls ? (
            <View
              style={{
                display: "flex",
                flexDirection: "row",
                alignItems: "center",
                gap: 4,
                paddingRight: 8,
              }}
            >
              <WindowButton
                testID="window-minimize"
                label="Minimize"
                glyph="minimize"
                control="minimize"
                onPress={() => props.win.minimize()}
              />
              {maximized() ? (
                <WindowButton
                  testID="window-restore"
                  label="Restore"
                  glyph="restore"
                  control="maximize"
                  onPress={() => props.win.setMode("normal")}
                />
              ) : (
                <WindowButton
                  testID="window-maximize"
                  label="Maximize"
                  glyph="maximize"
                  control="maximize"
                  onPress={() => props.win.setMode("maximized")}
                />
              )}
              <WindowButton
                testID="window-close"
                label="Close"
                glyph="close"
                control="close"
                onPress={() => props.win.close()}
              />
            </View>
          ) : null}
        </View>
      </View>
      <View
        style={{
          width: "100%",
          paddingHorizontal: 20,
          paddingBottom: 20,
          backgroundColor: COL_TOPBAR,
          display: "flex",
          flexDirection: "row",
          alignItems: "center",
        }}
        desktop={{ windowDrag: true }}
      >
        <View
          style={{
            maxWidth: 1100,
            width: "100%",
            marginLeft: "auto",
            marginRight: "auto",
            display: "flex",
            flexDirection: "row",
            alignItems: "center",
            gap: 10,
          }}
        >
          <View
            testID="home-link"
            onPress={() => props.onHome()}
            style={{
              display: "flex",
              flexDirection: "row",
              alignItems: "center",
              gap: 10,
              cursor: "pointer",
            }}
          >
            <Image
              src={telegramPlane}
              style={{ width: 20, height: 20, flexShrink: 0 }}
            />
            <Text
              style={{
                fontSize: 16,
                fontWeight: "bold",
                color: COL_WHITE,
                lineHeight: 20,
              }}
            >
              {"TL-Schema Explorer (Layer " + layer + ")"}
            </Text>
          </View>
          <View
            style={{
              flex: 1,
              display: "flex",
              flexDirection: "row",
              alignItems: "center",
              justifyContent: "flex-end",
              gap: 15,
            }}
          >
            <View
              testID="schema.json"
              onPress={() => downloadSchema("schema.json")}
              style={{
                display: "flex",
                flexDirection: "row",
                alignItems: "center",
                gap: 6,
                cursor: "pointer",
              }}
            >
              <Image
                src={cloudDownload}
                style={{ width: 20, height: 20, flexShrink: 0 }}
              />
              <Text style={{ fontSize: 16, color: COL_WHITE, lineHeight: 20 }}>
                {"schema.json"}
              </Text>
            </View>
            <View
              testID="schema.tl"
              onPress={() => downloadSchema("schema.tl")}
              style={{
                display: "flex",
                flexDirection: "row",
                alignItems: "center",
                gap: 6,
                cursor: "pointer",
              }}
            >
              <Image
                src={cloudDownload}
                style={{ width: 20, height: 20, flexShrink: 0 }}
              />
              <Text style={{ fontSize: 16, color: COL_WHITE, lineHeight: 20 }}>
                {"schema.tl"}
              </Text>
            </View>
          </View>
        </View>
      </View>
    </View>
  );
}
