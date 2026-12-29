import { computed, effect, Image, keymap, Scroll, signal, Text, untracked, View } from "nsh";
import type { Accessor, InputRef, ScrollRef, Signal } from "nsh";
import { Input } from "nsh/base";
import searchIcon from "../resources/img/ic_search_black_24px.svg";
import type { Kind, SearchResult } from "./native";
import { getCatalog, randomMethodName, searchSchema } from "./native";
import type { Route } from "./routes";
import { routeFromSearch } from "./routes";
import {
  COL_LINK,
  COL_SELECTED,
  COL_TEXT,
  COL_TOPBAR,
  COL_WHITE,
  HERO_INPUT_SHADOW,
  TYPEAHEAD_SHADOW,
} from "./theme";
import { Badge, Tip } from "./widgets";

const LISTING_START = 10;
const LISTING_PAGE = 50;
const TYPEAHEAD_ROW_HEIGHT = 50;
const TYPEAHEAD_VIEWPORT = 300;

function ListingColumn(props: {
  index: number;
  title: string;
  kind: Kind;
  plural: string;
  names: string[];
  visible: Signal<number[]>;
  store: { cols: number[] };
  active: Accessor<boolean>;
  onNavigate: (route: Route) => void;
}) {
  const idx = props.index;
  const total = props.names.length;
  const scrollRef = signal<ScrollRef | null>(null);
  const metrics = { offset: 0, contentH: 0, viewH: 0 };
  let pulled = false;
  let restoring = false;
  let restoreTarget = 0;

  const visibleNames = computed(() => {
    const raw = props.visible()[idx] ?? 0;
    const n = Math.max(0, Math.min(raw, total));
    return props.names.slice(0, n);
  });
  const showMore = computed(() => {
    const raw = props.visible()[idx] ?? 0;
    return Math.min(raw, total) < total;
  });

  const atEnd = () => {
    return (
      metrics.viewH > 0 &&
      metrics.contentH > metrics.viewH + 0.5 &&
      metrics.offset + metrics.viewH >= metrics.contentH - 1.5
    );
  };

  const addPullPage = () => {
    props.visible.update((v) => {
      const next = v.slice();
      const clamped = Math.min(next[idx] ?? 0, total);
      if (clamped < total) next[idx] = clamped + LISTING_PAGE;
      return next;
    });
  };

  const addMorePage = () => {
    props.visible.update((v) => {
      const next = v.slice();
      next[idx] = (next[idx] ?? 0) + LISTING_PAGE;
      return next;
    });
  };

  const pullIfAtEnd = () => {
    if (!props.active() || pulled) return;
    if (!atEnd()) return;
    const clamped = Math.min(props.visible()[idx] ?? 0, total);
    if (clamped >= total) return;
    pulled = true;
    addPullPage();
  };

  effect(() => {
    if (!props.active()) return;
    const ref = scrollRef();
    if (!ref) return;
    const saved = props.store.cols[idx] ?? 0;
    if (saved > 0.5) {
      restoring = true;
      restoreTarget = saved;
      untracked(() => {
        ref.scrollTo({ x: 0, y: saved, animated: false });
      });
    }
  });

  return (
    <View
      style={{
        flex: 1,
        minWidth: 0,
        height: "100%",
        display: "flex",
        flexDirection: "column",
        alignItems: "flex-start",
      }}
    >
      <Text
        testID={"listing-title-" + idx}
        tooltip={<Tip label={total + " " + props.plural} />}
        style={{
          marginBottom: 12,
          fontSize: 17,
          fontWeight: 900,
          lineHeight: 22,
          color: "#000000",
        }}
      >
        {props.title}
      </Text>
      <Scroll
        ref={scrollRef}
        style={{ flex: 1, minHeight: 0, width: "100%" }}
        onScroll={(e) => {
          if (!props.active()) return;
          const y = e.offset.y;
          const prev = metrics.offset;
          metrics.offset = y;
          metrics.contentH = e.contentSize.height;
          metrics.viewH = e.size.height;
          props.store.cols[idx] = y;
          if (restoring) {
            if (Math.abs(y - restoreTarget) <= 1) {
              restoring = false;
              if (!atEnd()) pulled = false;
              return;
            }
            restoring = false;
          }
          if (!atEnd()) pulled = false;
          if (y > prev + 0.5 && atEnd() && !pulled) {
            pullIfAtEnd();
          }
        }}
        onWheel={(e) => {
          if (!props.active()) return;
          if (e.delta.y <= 0) return;
          restoring = false;
          if (atEnd() && !pulled) pullIfAtEnd();
        }}
      >
        <View
          style={{
            width: "100%",
            display: "flex",
            flexDirection: "column",
            alignItems: "stretch",
          }}
        >
          <Each of={visibleNames()} key="index">
            {(name, index) => (
              <Text
                testID={"listing-" + props.kind + "-" + name()}
                tooltip={<Tip label={name()} />}
                onPress={() =>
                  props.onNavigate({ kind: props.kind, name: name() })
                }
                style={{
                  width: "100%",
                  marginBottom: 8,
                  cursor: "pointer",
                  fontSize: 16,
                  lineHeight: 22,
                  color: COL_LINK,
                  numberOfLines: 1,
                  textOverflow: "ellipsis",
                }}
              >
                {name()}
              </Text>
            )}
          </Each>
          {showMore() ? (
            <Text
              testID={"more-" + idx}
              onPress={addMorePage}
              style={{
                width: "100%",
                marginBottom: 8,
                cursor: "pointer",
                fontSize: 16,
                fontWeight: "bold",
                lineHeight: 22,
                color: COL_LINK,
              }}
            >
              {"more"}
            </Text>
          ) : null}
        </View>
      </Scroll>
    </View>
  );
}

export function Home(props: {
  active: Accessor<boolean>;
  onNavigate: (route: Route) => void;
}) {
  const searchText = signal("");
  const typeaheadOpen = signal(false);
  const selected = signal(0);
  const visible = signal<number[]>([LISTING_START, LISTING_START, LISTING_START]);
  const placeholder = signal(randomMethodName());
  const taRef = signal<ScrollRef | null>(null);
  const searchRef = signal<InputRef | null>(null);
  const store = { typeaheadY: 0, cols: [0, 0, 0] };
  const catalog = getCatalog();

  const results = computed(() => {
    const term = searchText();
    if (term.length === 0) return [] as SearchResult[];
    return searchSchema(term).slice(0, 50);
  });

  effect(() => {
    const id = setInterval(() => {
      placeholder.set(randomMethodName());
    }, 5000);
    return () => {
      clearInterval(id);
    };
  });

  effect(() => {
    if (!props.active()) return;
    if (!typeaheadOpen()) return;
    const ref = taRef();
    if (!ref) return;
    const saved = store.typeaheadY;
    untracked(() => {
      ref.scrollTo({ x: 0, y: saved, animated: false });
    });
  });

  const navigateFromHome = (route: Route) => {
    const input = searchRef();
    if (input) input.blur();
    props.onNavigate(route);
  };

  const selectResult = (result: SearchResult) => {
    typeaheadOpen.set(false);
    selected.set(0);
    searchText.set("");
    store.typeaheadY = 0;
    navigateFromHome(routeFromSearch(result.kind, result.name));
  };

  const submitSelected = () => {
    if (!typeaheadOpen()) return;
    const list = results();
    const item = list[selected()];
    if (item) selectResult(item);
  };

  const scrollSelectedToCenter = (sel: number) => {
    const ref = taRef();
    if (!ref) return;
    const y = Math.max(
      0,
      sel * TYPEAHEAD_ROW_HEIGHT - (TYPEAHEAD_VIEWPORT - TYPEAHEAD_ROW_HEIGHT) / 2,
    );
    untracked(() => {
      ref.scrollTo({ x: 0, y, animated: false });
    });
  };

  keymap.bind(
    "up",
    () => {
      if (!props.active()) return;
      const cur = selected();
      const next = cur > 0 ? cur - 1 : cur;
      if (next !== cur) selected.set(next);
      if (typeaheadOpen()) scrollSelectedToCenter(next);
    },
    { when: "always" },
  );

  keymap.bind(
    "down",
    () => {
      if (!props.active()) return;
      const cur = selected();
      const next = cur < 100 ? cur + 1 : cur;
      if (next !== cur) selected.set(next);
      if (typeaheadOpen()) scrollSelectedToCenter(next);
    },
    { when: "always" },
  );

  keymap.bind(
    "enter",
    () => {
      if (!props.active()) return;
      submitSelected();
    },
    { when: "always" },
  );

  const handleSearchChange = (value: string) => {
    searchText.set(value);
    selected.set(0);
    typeaheadOpen.set(true);
    store.typeaheadY = 0;
    const ref = taRef();
    if (ref) {
      untracked(() => {
        ref.scrollTo({ x: 0, y: 0, animated: false });
      });
    }
  };

  return (
    <View
      style={{
        display: props.active() ? "flex" : "none",
        width: "100%",
        flex: 1,
        minHeight: 0,
        flexDirection: "column",
      }}
    >
      <View
        style={{
          width: "100%",
          flexShrink: 0,
          paddingVertical: 100,
          backgroundColor: COL_TOPBAR,
          display: "flex",
          flexDirection: "column",
          alignItems: "center",
        }}
      >
        <Text
          style={{
            marginBottom: 40,
            fontSize: 21,
            lineHeight: 26,
            color: COL_WHITE,
          }}
        >
          {"Search for Telegram API methods, constructors, and types"}
        </Text>
        <View
          testID="hero-search"
          style={{
            position: "relative",
            width: 500,
            display: "flex",
            flexDirection: "column",
            alignItems: "flex-start",
          }}
        >
          <View style={{ position: "relative", width: "100%" }}>
            <Input
              ref={searchRef}
              value={searchText()}
              onChange={(e) => handleSearchChange(e.value)}
              onFocus={() => typeaheadOpen.set(true)}
              onSubmit={() => submitSelected()}
              placeholder={placeholder()}
              accessibilityLabel="Search the schema"
              style={{
                width: "100%",
                height: "auto",
                fontSize: 17,
                paddingTop: 10,
                paddingBottom: 10,
                paddingLeft: 40,
                paddingRight: 10,
                backgroundColor: COL_WHITE,
                borderRadius: 10,
                borderWidth: 0,
                outlineWidth: 0,
                color: COL_TEXT,
                boxShadow: HERO_INPUT_SHADOW,
                placeholderColor: "#757575",
                caretColor: COL_TEXT,
              }}
            />
            <Image
              src={searchIcon}
              style={{
                position: "absolute",
                left: 13,
                top: 12,
                width: 20,
                height: 20,
                pointerEvents: "none",
              }}
            />
          </View>
          {typeaheadOpen() ? (
            <View
              style={{
                position: "absolute",
                top: 32,
                left: 0,
                zIndex: 10,
                width: 500,
                maxHeight: 310,
                paddingTop: 10,
                backgroundColor: COL_WHITE,
                borderBottomLeftRadius: 10,
                borderBottomRightRadius: 10,
                overflow: "hidden",
                boxShadow: TYPEAHEAD_SHADOW,
              }}
            >
              <Scroll
                ref={taRef}
                style={{ width: "100%", maxHeight: 300 }}
                onScroll={(e) => {
                  if (!props.active()) return;
                  store.typeaheadY = e.offset.y;
                }}
              >
                <Each of={results()} key="index">
                  {(item, index) => (
                    <View
                      testID={"typeahead-row-" + index()}
                      onPress={() => selectResult(item())}
                      style={{
                        width: "100%",
                        display: "flex",
                        flexDirection: "row",
                        alignItems: "center",
                        gap: 5,
                        paddingVertical: 15,
                        paddingHorizontal: 10,
                        backgroundColor:
                          selected() === index() ? COL_SELECTED : COL_WHITE,
                        cursor: "pointer",
                      }}
                    >
                      <Badge kind={item().kind} boxSize={20} fontSize={14} />
                      <Text
                        style={{
                          fontSize: 16,
                          lineHeight: 20,
                          color: COL_TEXT,
                        }}
                      >
                        {item().name}
                      </Text>
                    </View>
                  )}
                </Each>
              </Scroll>
            </View>
          ) : null}
        </View>
      </View>
      <View
        style={{
          width: "100%",
          maxWidth: 900,
          marginLeft: "auto",
          marginRight: "auto",
          marginTop: 30,
          marginBottom: 60,
          flex: 1,
          minHeight: 0,
          display: "flex",
          flexDirection: "row",
          alignItems: "stretch",
          gap: 30,
        }}
      >
        <ListingColumn
          index={0}
          title="METHODS"
          kind="method"
          plural="Methods"
          names={catalog.methods}
          visible={visible}
          store={store}
          active={props.active}
          onNavigate={navigateFromHome}
        />
        <ListingColumn
          index={1}
          title="CONSTRUCTORS"
          kind="constructor"
          plural="Constructors"
          names={catalog.constructors}
          visible={visible}
          store={store}
          active={props.active}
          onNavigate={navigateFromHome}
        />
        <ListingColumn
          index={2}
          title="TYPES"
          kind="type"
          plural="Types"
          names={catalog.types}
          visible={visible}
          store={store}
          active={props.active}
          onNavigate={navigateFromHome}
        />
      </View>
    </View>
  );
}
