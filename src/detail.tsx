import { computed, Scroll, signal, Text, View } from "nsh";
import type { InputStyle, Signal } from "nsh";
import { Checkbox, Input } from "nsh/base";
import type { DetailInfo, InputKind, Kind, ParamInfo } from "./native";
import { getDetail, getExample, parseMarkdown } from "./native";
import type { Route } from "./routes";
import {
  COL_BG,
  COL_BORDER,
  COL_CODE_BG,
  COL_CODE_KEY,
  COL_CODE_LIT,
  COL_CODE_NUM,
  COL_CODE_STR,
  COL_CODE_TEXT,
  COL_LINK,
  COL_PRIMARY,
  COL_TEXT,
  COL_WHITE,
  FONT_MONO,
} from "./theme";
import { Markdown } from "./markdown";
import { Badge, openExternalUrl } from "./widgets";

interface CodeSegment {
  text: string;
  color: string;
}

function pushValueSegments(raw: string, segs: CodeSegment[]) {
  let value = raw;
  let comma = "";
  if (value.endsWith(",")) {
    value = value.slice(0, value.length - 1);
    comma = ",";
  }
  const first = value.length > 0 ? value.charAt(0) : "";
  let color = COL_CODE_TEXT;
  if (first === '"') {
    color = COL_CODE_STR;
  } else if ((first >= "0" && first <= "9") || first === "-") {
    color = COL_CODE_NUM;
  } else if (value === "true" || value === "false" || value === "null") {
    color = COL_CODE_LIT;
  }
  if (value.length > 0) segs.push({ text: value, color });
  if (comma.length > 0) segs.push({ text: comma, color: COL_CODE_TEXT });
}

function lineSegments(line: string): CodeSegment[] {
  const segs: CodeSegment[] = [];
  let indent = 0;
  while (indent < line.length && line.charAt(indent) === " ") indent += 1;
  const trimmed = line.slice(indent);
  if (indent > 0) {
    segs.push({ text: line.slice(0, indent), color: COL_CODE_TEXT });
  }
  if (trimmed.startsWith('"')) {
    const idx = trimmed.indexOf('": ');
    if (idx >= 0) {
      segs.push({ text: trimmed.slice(0, idx + 1), color: COL_CODE_KEY });
      segs.push({ text: ": ", color: COL_CODE_TEXT });
      pushValueSegments(trimmed.slice(idx + 3), segs);
      return segs;
    }
  }
  pushValueSegments(trimmed, segs);
  return segs;
}

function renderCodeLine(line: string) {
  if (line.trim().length === 0) return " ";
  return lineSegments(line).map((seg) => (
    <Text style={{ color: seg.color }}>{seg.text}</Text>
  ));
}

function inputFieldStyle(): InputStyle {
  return {
    width: "100%",
    maxWidth: 220,
    height: "auto",
    fontSize: 16,
    paddingVertical: 6,
    paddingHorizontal: 10,
    backgroundColor: COL_WHITE,
    borderRadius: 5,
    borderWidth: 1,
    borderColor: COL_BORDER,
    color: COL_TEXT,
    placeholderColor: "#757575",
    caretColor: COL_TEXT,
    outlineWidth: 0,
  };
}

function ParamRow(props: {
  param: ParamInfo;
  isMethod: boolean;
  texts: Signal<Record<string, string>>;
  bools: Signal<Record<string, boolean>>;
  onNavigate: (route: Route) => void;
}) {
  const p = props.param;
  const hidden = props.isMethod && p.name === "flags";
  const inputKind: InputKind = p.inputKind;
  const name = p.name;
  const actualType = p.actualType;
  const ty = p.ty;

  const valueCell = hidden ? null : inputKind === "checkbox" ? (
    <Checkbox
      testID={"param-" + name}
      accessibilityLabel={name}
      checked={props.bools()[name] === true}
      onChange={(e) => {
        const next = e.checked;
        props.bools.update((prev) => {
          const copy: Record<string, boolean> = { ...prev };
          copy[name] = next;
          return copy;
        });
      }}
      style={{
        display: "flex",
        flexDirection: "row",
        alignItems: "flex-start",
        gap: 8,
        cursor: "pointer",
      }}
      indicator={
        <View
          style={{
            width: 16,
            height: 16,
            marginTop: 2,
            flexShrink: 0,
            borderRadius: 3,
            borderWidth: 1,
            borderColor: props.bools()[name] === true ? COL_PRIMARY : COL_BORDER,
            backgroundColor:
              props.bools()[name] === true ? COL_PRIMARY : COL_WHITE,
            display: "flex",
            flexDirection: "row",
            alignItems: "center",
            justifyContent: "center",
          }}
        >
          {props.bools()[name] === true ? (
            <View
              style={{
                width: 7,
                height: 4,
                borderLeftWidth: 2,
                borderBottomWidth: 2,
                borderColor: COL_WHITE,
                transform: "rotate(-45deg)",
                marginTop: -2,
              }}
            />
          ) : null}
        </View>
      }
    >
      <Text
        style={{
          flex: 1,
          minWidth: 0,
          fontSize: 16,
          lineHeight: 20,
          color: COL_TEXT,
        }}
      >
        {p.name}
      </Text>
    </Checkbox>
  ) : inputKind === "text" || inputKind === "number" ? (
    <Input
      testID={"param-" + name}
      accessibilityLabel={name}
      value={props.texts()[name] ?? ""}
      onChange={(e) => {
        const next = e.value;
        props.texts.update((prev) => {
          const copy: Record<string, string> = { ...prev };
          copy[name] = next;
          return copy;
        });
      }}
      style={inputFieldStyle()}
    />
  ) : null;

  return (
    <View
      style={{
        width: "100%",
        display: "flex",
        flexDirection: "row",
        alignItems: "stretch",
        borderTopWidth: 1,
        borderTopColor: COL_BORDER,
      }}
    >
      <View style={{ width: 220, padding: 10 }}>
        <Text style={{ fontSize: 16, lineHeight: 22, color: COL_TEXT }}>
          {p.name}
        </Text>
      </View>
      <Text
        testID={"type-link-" + name}
        accessibilityLabel={ty}
        role="button"
        onPress={() =>
          props.onNavigate({ kind: "type", name: actualType })
        }
        style={{
          width: 260,
          padding: 10,
          cursor: "pointer",
          fontSize: 16,
          lineHeight: 22,
          color: COL_LINK,
        }}
      >
        {p.ty}
      </Text>
      <View style={{ flex: 1, padding: 10 }}>{valueCell}</View>
    </View>
  );
}

function paramsTableView(
  info: DetailInfo,
  isMethod: boolean,
  texts: Signal<Record<string, string>>,
  bools: Signal<Record<string, boolean>>,
  onNavigate: (route: Route) => void,
) {
  return (
    <View style={{ width: "100%" }}>
      <View
        style={{
          width: "100%",
          display: "flex",
          flexDirection: "row",
          alignItems: "stretch",
        }}
      >
        <View style={{ width: 220, padding: 10 }}>
          <Text
            style={{
              fontSize: 16,
              fontWeight: "bold",
              lineHeight: 22,
              color: COL_TEXT,
            }}
          >
            {"Name"}
          </Text>
        </View>
        <View style={{ width: 260, padding: 10 }}>
          <Text
            style={{
              fontSize: 16,
              fontWeight: "bold",
              lineHeight: 22,
              color: COL_TEXT,
            }}
          >
            {"Type"}
          </Text>
        </View>
        <View style={{ flex: 1, padding: 10 }}>
          <Text
            style={{
              fontSize: 16,
              fontWeight: "bold",
              lineHeight: 22,
              color: COL_TEXT,
            }}
          >
            {"Value"}
          </Text>
        </View>
      </View>
      {info.params.map((param) => (
        <ParamRow
          param={param}
          isMethod={isMethod}
          texts={texts}
          bools={bools}
          onNavigate={onNavigate}
        />
      ))}
    </View>
  );
}

function PlaygroundNote() {
  return (
    <Text
      testID="playground-note"
      style={{
        marginBottom: 14,
        fontSize: 16,
        lineHeight: 24,
        color: COL_TEXT,
      }}
    >
      {"You can use this example in the API Playground at "}
      <Text
        testID="playground-note-link"
        style={{
          color: COL_LINK,
          textDecorationLine: "underline",
          textDecorationColor: COL_LINK,
        }}
        onPress={() => openExternalUrl("https://web.telegram.org/z/")}
      >
        {"Telegram for Devs"}
      </Text>
      {". "}
      <Text style={{ fontWeight: "bold" }}>{"Please note"}</Text>
      {" that only primitive types (such as numbers and strings) are supported. You will need to go to other constructors' pages to build them."}
    </Text>
  );
}

function SectionHeading(props: { label: string }) {
  return (
    <Text
      style={{
        marginTop: 32,
        marginBottom: 16,
        fontSize: 24,
        fontWeight: "bold",
        lineHeight: 32,
        color: COL_TEXT,
      }}
    >
      {props.label}
    </Text>
  );
}

function DetailTitle(props: { kind: Kind; title: string }) {
  return (
    <View
      style={{
        display: "flex",
        flexDirection: "row",
        alignItems: "center",
        gap: 10,
        marginBottom: 10,
      }}
    >
      <Badge kind={props.kind} boxSize={30} fontSize={22} />
      <Text
        style={{
          fontFamily: FONT_MONO,
          fontSize: 32,
          fontWeight: "bold",
          lineHeight: 38,
          color: COL_TEXT,
        }}
      >
        {props.title}
      </Text>
    </View>
  );
}

export function Detail(props: {
  kind: Kind;
  name: string;
  onNavigate: (route: Route) => void;
}) {
  const kind = props.kind;
  const name = props.name;
  const info = getDetail(kind, name);
  if (!info.found) return null;

  const blocks = computed(() => parseMarkdown(info.doc));
  const texts = signal<Record<string, string>>({});
  const bools = signal<Record<string, boolean>>({});
  const codeLines = computed(() => {
    const json = getExample(kind, name, texts(), bools());
    return json.split("\n");
  });

  if (kind === "type") {
    return (
      <Scroll style={{ flex: 1, minHeight: 0, width: "100%" }}>
        <View
          style={{
            maxWidth: 1100,
            width: "100%",
            marginLeft: "auto",
            marginRight: "auto",
            marginVertical: 24,
            paddingHorizontal: 24,
            display: "flex",
            flexDirection: "column",
            alignItems: "flex-start",
          }}
        >
          <DetailTitle kind={kind} title={info.title} />
          <SectionHeading label="Constructors" />
          <View style={{ width: "100%" }}>
            <View style={{ width: "100%", padding: 10 }}>
              <Text
                style={{
                  fontSize: 16,
                  fontWeight: "bold",
                  lineHeight: 22,
                  color: COL_TEXT,
                }}
              >
                {"Predicate"}
              </Text>
            </View>
            {info.constructors.map((pred) => (
              <Text
                testID={"constructor-link-" + pred}
                onPress={() =>
                  props.onNavigate({ kind: "constructor", name: pred })
                }
                style={{
                  width: "100%",
                  padding: 10,
                  borderTopWidth: 1,
                  borderTopColor: COL_BORDER,
                  cursor: "pointer",
                  fontSize: 16,
                  lineHeight: 22,
                  color: COL_LINK,
                }}
              >
                {pred}
              </Text>
            ))}
          </View>
        </View>
      </Scroll>
    );
  }

  const isMethod = kind === "method";
  return (
    <Scroll style={{ flex: 1, minHeight: 0, width: "100%" }}>
      <View
        style={{
          maxWidth: 1100,
          width: "100%",
          marginLeft: "auto",
          marginRight: "auto",
          marginVertical: 24,
          paddingHorizontal: 24,
          display: "flex",
          flexDirection: "column",
          alignItems: "flex-start",
        }}
      >
        <DetailTitle kind={kind} title={info.title} />
        {info.doc.length > 0 ? (
          <Markdown blocks={blocks()} onNavigate={props.onNavigate} />
        ) : null}
        <SectionHeading label={info.tableTitle} />
        {info.params.length === 0 ? (
          <Text style={{ fontSize: 16, lineHeight: 24, color: COL_TEXT }}>
            {info.emptyText}
          </Text>
        ) : (
          paramsTableView(info, isMethod, texts, bools, props.onNavigate)
        )}
        <View
          style={{
            marginTop: 24,
            marginBottom: 8,
            display: "flex",
            flexDirection: "row",
            alignItems: "center",
          }}
        >
          <Text
            style={{
              fontSize: 20,
              fontWeight: "bold",
              lineHeight: 28,
              color: COL_TEXT,
            }}
          >
            {info.returnsWord + " "}
          </Text>
          <Text
            testID="returns-link"
            role="button"
            accessibilityLabel={info.resultType}
            onPress={() =>
              props.onNavigate({
                kind: "type",
                name: info.resultTypeActual,
              })
            }
            style={{
              fontSize: 20,
              fontWeight: "bold",
              lineHeight: 28,
              cursor: "pointer",
              color: COL_LINK,
            }}
          >
            {info.resultType}
          </Text>
        </View>
        <SectionHeading label="Example (beta)" />
        {info.params.length > 0 ? (
          <Text
            style={{
              marginBottom: 10,
              fontSize: 16,
              lineHeight: 24,
              color: COL_TEXT,
            }}
          >
            {"Type values in the table above to update the example below."}
          </Text>
        ) : null}
        <PlaygroundNote />
        <View
          style={{
            width: "100%",
            backgroundColor: COL_CODE_BG,
            borderRadius: 5,
            borderWidth: 1,
            borderColor: COL_BORDER,
            padding: 16,
          }}
        >
          <Scroll horizontal style={{ width: "100%" }}>
            <View
              style={{
                display: "flex",
                flexDirection: "column",
                alignItems: "flex-start",
              }}
            >
              <Each of={codeLines()} key="index">
                {(line) => (
                  <Text
                    style={{
                      flexShrink: 0,
                      alignSelf: "flex-start",
                      numberOfLines: 1,
                      textOverflow: "clip",
                      fontFamily: FONT_MONO,
                      fontSize: 14,
                      lineHeight: 19.6,
                      color: COL_CODE_TEXT,
                    }}
                  >
                    {renderCodeLine(line())}
                  </Text>
                )}
              </Each>
            </View>
          </Scroll>
        </View>
      </View>
    </Scroll>
  );
}
