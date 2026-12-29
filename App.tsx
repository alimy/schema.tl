import { batch, computed, effect, mount, platform, signal, View } from "nsh";
import type { ViewStyle } from "nsh";
import { currentWindow, isAvailable, Window } from "nsh/desktop";
import { Detail } from "./src/detail";
import { Header } from "./src/header";
import { Home } from "./src/home";
import { getDetail, getRouteTitle } from "./src/native";
import type { Kind } from "./src/native";
import type { Route } from "./src/routes";
import { HOME_ROUTE } from "./src/routes";
import { COL_BG } from "./src/theme";

interface DetailTarget {
  kind: Kind;
  name: string;
}

function resizeStripStyle(extra: ViewStyle): ViewStyle {
  return {
    position: "absolute",
    zIndex: 1000,
    ...extra,
  };
}

function Root() {
  const win = currentWindow();
  const history = signal<Route[]>([HOME_ROUTE]);
  const historyIndex = signal(0);
  const navToken = signal(0);

  const route = computed(() => {
    const list = history();
    const index = historyIndex();
    return list[index] ?? HOME_ROUTE;
  });
  const canBack = computed(() => historyIndex() > 0);
  const canForward = computed(
    () => historyIndex() + 1 < history().length,
  );
  const detailTarget = computed<DetailTarget | null>(() => {
    const current = route();
    if (current.kind === "home") return null;
    const info = getDetail(current.kind, current.name);
    if (!info.found) return null;
    return { kind: current.kind, name: current.name };
  });
  const title = computed(() => {
    const current = route();
    if (current.kind === "home") return "TL-Schema Explorer";
    return getRouteTitle(current.kind, current.name);
  });

  effect(() => {
    win.set({ title: title() });
  });

  const navigate = (next: Route) => {
    batch(() => {
      const index = historyIndex();
      const list = history();
      history.set([...list.slice(0, index + 1), next]);
      historyIndex.set(index + 1);
      navToken.update((token) => token + 1);
    });
  };

  const goBack = () => {
    const index = historyIndex();
    if (index <= 0) return;
    batch(() => {
      historyIndex.set(index - 1);
      navToken.update((token) => token + 1);
    });
  };

  const goForward = () => {
    const index = historyIndex();
    if (index + 1 >= history().length) return;
    batch(() => {
      historyIndex.set(index + 1);
      navToken.update((token) => token + 1);
    });
  };

  const goHome = () => navigate(HOME_ROUTE);
  const homeActive = () => detailTarget() === null;
  const isLinux = isAvailable && platform.os === "linux";

  return (
    <View
      style={{
        width: "100%",
        height: "100%",
        flex: 1,
        minHeight: 0,
        backgroundColor: COL_BG,
        display: "flex",
        flexDirection: "column",
        position: "relative",
      }}
    >
      <Header
        win={win}
        canBack={canBack}
        canForward={canForward}
        onBack={goBack}
        onForward={goForward}
        onHome={goHome}
      />
      <Home active={homeActive} onNavigate={navigate} />
      {detailTarget() !== null && navToken() >= 0 ? (
        <Detail
          kind={detailTarget()!.kind}
          name={detailTarget()!.name}
          onNavigate={navigate}
        />
      ) : null}
      {isLinux ? (
        <View
          desktop={{ windowResize: "top" }}
          style={resizeStripStyle({
            top: 0,
            left: 8,
            right: 8,
            height: 3,
          })}
        />
      ) : null}
      {isLinux ? (
        <View
          desktop={{ windowResize: "bottom" }}
          style={resizeStripStyle({
            bottom: 0,
            left: 8,
            right: 8,
            height: 4,
          })}
        />
      ) : null}
      {isLinux ? (
        <View
          desktop={{ windowResize: "left" }}
          style={resizeStripStyle({
            left: 0,
            top: 8,
            bottom: 8,
            width: 4,
          })}
        />
      ) : null}
      {isLinux ? (
        <View
          desktop={{ windowResize: "right" }}
          style={resizeStripStyle({
            right: 0,
            top: 8,
            bottom: 8,
            width: 4,
          })}
        />
      ) : null}
      {isLinux ? (
        <View
          desktop={{ windowResize: "topLeft" }}
          style={resizeStripStyle({
            top: 0,
            left: 0,
            width: 8,
            height: 8,
          })}
        />
      ) : null}
      {isLinux ? (
        <View
          desktop={{ windowResize: "topRight" }}
          style={resizeStripStyle({
            top: 0,
            right: 0,
            width: 8,
            height: 8,
          })}
        />
      ) : null}
      {isLinux ? (
        <View
          desktop={{ windowResize: "bottomLeft" }}
          style={resizeStripStyle({
            bottom: 0,
            left: 0,
            width: 8,
            height: 8,
          })}
        />
      ) : null}
      {isLinux ? (
        <View
          desktop={{ windowResize: "bottomRight" }}
          style={resizeStripStyle({
            bottom: 0,
            right: 0,
            width: 8,
            height: 8,
          })}
        />
      ) : null}
    </View>
  );
}

function App() {
  const isMac = platform.os === "macos";
  return (
    <Window
      id="main"
      title="TL-Schema Explorer"
      defaultSize={{ width: 1100, height: 800 }}
      minSize={{ width: 700, height: 500 }}
      titleBar={isMac ? { style: "hidden" } : { style: "default" }}
      frame={isMac ? "default" : "none"}
    >
      <Root />
    </Window>
  );
}

mount(() => <App />);
