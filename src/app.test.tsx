import { expect, open, test } from "nsh/test";

const DESKTOP = { width: 1100, height: 800 };

test("home renders header, hero, listings and linux window controls", async () => {
  const app = await open("../App.tsx", { platform: "linux", ...DESKTOP });
  expect(app.texts()).toContain("TL-Schema Explorer (Layer 233)");
  expect(app.texts()).toContain("Search for Telegram API methods, constructors, and types");
  expect(app.texts()).toContain("METHODS");
  expect(app.texts()).toContain("CONSTRUCTORS");
  expect(app.texts()).toContain("TYPES");
  expect(app.shows("id:hero-search")).toBe(true);
  expect(app.shows("id:listing-method-account.acceptAuthorization")).toBe(true);
  expect(app.shows("id:listing-method-account.cancelPasswordEmail")).toBe(true);
  expect(app.shows("id:listing-constructor-account.authorizationForm")).toBe(true);
  expect(app.shows("id:listing-type-AccountDaysTTL")).toBe(true);
  expect(app.shows("id:more-0")).toBe(true);
  expect(app.shows("id:more-1")).toBe(true);
  expect(app.shows("id:more-2")).toBe(true);
  expect(app.enabled("id:back")).toBe(false);
  expect(app.enabled("id:forward")).toBe(false);
  expect(app.shows("id:window-minimize")).toBe(true);
  expect(app.shows("id:window-maximize")).toBe(true);
  expect(app.shows("id:window-close")).toBe(true);
  expect(app.viewStyle("id:listing-title-0")).toBeTruthy();
});

test("home remains usable at the 900x600 minimum window size", async () => {
  const app = await open("../App.tsx", { platform: "linux", width: 900, height: 600 });
  const home = app.layout("id:home-link")!;
  const json = app.layout("id:schema.json")!;
  const tl = app.layout("id:schema.tl")!;
  const close = app.layout("id:window-close")!;
  expect(home.x + home.width).toBeLessThan(json.x);
  expect(json.x + json.width).toBeLessThan(tl.x);
  expect(tl.x + tl.width).toBeLessThanOrEqual(900);
  expect(close.x + close.width).toBeLessThanOrEqual(900);
  const hero = app.layout("id:hero-search")!;
  expect(hero.x).toBeGreaterThanOrEqual(0);
  expect(hero.width).toBe(500);
  expect(hero.x + hero.width).toBeLessThanOrEqual(900);
  for (const index of [0, 1, 2]) {
    const title = app.layout("id:listing-title-" + index)!;
    expect(title.clipped).toBe(false);
    expect(title.width).toBeGreaterThan(40);
    expect(title.x).toBeGreaterThanOrEqual(0);
    expect(title.x + title.width).toBeLessThanOrEqual(900);
  }
  const firstRow = app.layout("id:listing-method-account.acceptAuthorization")!;
  expect(firstRow.width).toBeGreaterThan(200);
  expect(firstRow.clipped).toBe(false);
  expect(app.shows("id:listing-method-account.acceptAuthorization")).toBe(true);
  expect(app.shows("id:listing-constructor-account.authorizationForm")).toBe(true);
  expect(app.shows("id:listing-type-AccountDaysTTL")).toBe(true);
});

test("home search, typeahead, keyboard and navigation, history and title", async () => {
  const app = await open("../App.tsx", { platform: "linux", ...DESKTOP });
  const input = "label:Search the schema";
  await app.type(input, "auth.sendCode");
  expect(app.shows("id:typeahead-row-0")).toBe(true);
  expect(app.texts()).toContain("auth.sendCode");
  // selected row initially highlighted
  expect(app.viewStyle("id:typeahead-row-0")?.backgroundColor).toBe("#e0e0e0ff");
  await app.keyboard.press("down");
  expect(app.viewStyle("id:typeahead-row-0")?.backgroundColor).toBe("#ffffffff");
  await app.keyboard.press("up");
  expect(app.viewStyle("id:typeahead-row-0")?.backgroundColor).toBe("#e0e0e0ff");
  await app.keyboard.press("enter");
  expect(app.shows("id:typeahead-row-0")).toBe(false);
  // detail page
  const title = app.texts().find((t) => t.startsWith("auth.sendCode#"));
  expect(title).toBeTruthy();
  expect(app.texts()).toContain("Parameters");
  expect(app.texts()).toContain("Type values in the table above to update the example below.");
  expect(app.shows("id:param-phone_number")).toBe(true);
  expect(app.shows("id:param-api_id")).toBe(true);
  expect(app.shows("id:param-api_hash")).toBe(true);
  expect(app.count("id:param-settings")).toBe(0);
  expect(app.shows("id:type-link-settings")).toBe(true);
  expect(app.shows("id:returns-link")).toBe(true);
  expect(app.enabled("id:back")).toBe(true);
  expect(app.enabled("id:forward")).toBe(false);
  // edit fields and check example updates
  await app.type("label:phone_number", "+123");
  await app.type("label:api_id", "42");
  const after = app.texts();
  expect(after.join("|")).toContain("\"+123\"");
  expect(after.join("|")).toContain("42");
  // go back to home; selecting a result cleared the search input
  await app.press("id:back");
  expect(app.shows("id:hero-search")).toBe(true);
  expect(app.value(input)).toBe("");
  expect(app.shows("id:listing-method-account.acceptAuthorization")).toBe(true);
  expect(app.enabled("id:back")).toBe(false);
  expect(app.enabled("id:forward")).toBe(true);
  // go forward to fresh detail, inputs reset
  await app.press("id:forward");
  expect(app.value("label:phone_number")).toBe("");
  expect(app.value("label:api_id")).toBe("");
  expect(app.enabled("id:back")).toBe(true);
  expect(app.enabled("id:forward")).toBe(false);
});

test("detail returns link, type page and constructor page", async () => {
  const app = await open("../App.tsx", { platform: "linux", ...DESKTOP });
  await app.type("label:Search the schema", "account.getAccountTTL");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("This method has no fields.");
  expect(app.texts()).toContain("Returns ");
  expect(app.texts()).toContain("AccountDaysTTL");
  await app.press("id:returns-link");
  expect(app.texts()).toContain("Constructors");
  expect(app.texts()).toContain("Predicate");
  expect(app.shows("id:constructor-link-accountDaysTTL")).toBe(true);
  await app.press("id:constructor-link-accountDaysTTL");
  const title = app.texts().find((t) => t.startsWith("accountDaysTTL#"));
  expect(title).toBeTruthy();
  expect(app.texts()).toContain("Fields");
  expect(app.texts()).toContain("Constructs ");
  expect(app.texts()).toContain("AccountDaysTTL");
  await app.type("label:days", "7");
  expect(app.texts().join("|")).toContain("7");
});

test("checkbox playground and type link", async () => {
  const app = await open("../App.tsx", { platform: "linux", ...DESKTOP });
  await app.type("label:Search the schema", "account.updateStatus");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Parameters");
  expect(app.shows("id:param-offline")).toBe(true);
  const before = app.texts().join("|");
  expect(before).toContain("false");
  await app.press("id:param-offline");
  const after = app.texts().join("|");
  expect(after).toContain("true");
  // A parameter's type links to its type page.
  await app.press("id:back");
  await app.type("label:Search the schema", "auth.sendCode");
  await app.keyboard.press("enter");
  await app.press("id:type-link-settings");
  expect(app.texts()).toContain("Constructors");
  expect(app.shows("id:constructor-link-codeSettings")).toBe(true);
});

test("header home link and platform controls", async () => {
  for (const platform of ["macos", "web"] as const) {
    const app = await open("../App.tsx", { platform, ...DESKTOP });
    expect(app.shows("id:window-minimize")).toBe(false);
    expect(app.shows("id:window-maximize")).toBe(false);
    expect(app.shows("id:window-close")).toBe(false);
    expect(app.shows("id:back")).toBe(true);
    expect(app.shows("id:home-link")).toBe(true);
    await app.type("label:Search the schema", "auth.sendCode");
    await app.keyboard.press("enter");
    expect(app.shows("id:home-link")).toBe(true);
    await app.press("id:home-link");
    expect(app.shows("id:hero-search")).toBe(true);
    expect(app.enabled("id:back")).toBe(true);
  }
});

test("window controls on windows and linux", async () => {
  for (const platform of ["linux", "windows"] as const) {
    const app = await open("../App.tsx", { platform, ...DESKTOP });
    expect(app.shows("id:window-minimize")).toBe(true);
    expect(app.shows("id:window-maximize")).toBe(true);
    expect(app.shows("id:window-close")).toBe(true);
    expect(app.window("main").state()?.mode).toBe("normal");
    await app.press("id:window-maximize");
    expect(app.window("main").state()?.mode).toBe("maximized");
    expect(app.shows("id:window-restore")).toBe(true);
    expect(app.shows("id:window-maximize")).toBe(false);
    await app.press("id:window-restore");
    expect(app.window("main").state()?.mode).toBe("normal");
    expect(app.shows("id:window-maximize")).toBe(true);
    await app.press("id:window-minimize");
    expect(app.window("main").state()?.minimized).toBe(true);
  }
});

test("listing more and pull-up pagination", async () => {
  const app = await open("../App.tsx", { platform: "linux", ...DESKTOP });
  expect(app.shows("id:listing-method-account.createBusinessChatLink")).toBe(true);
  expect(app.shows("id:listing-method-account.createTheme")).toBe(false);
  expect(app.shows("id:listing-constructor-account.emailVerifiedLogin")).toBe(false);
  // Scrolling to the end pulls another page (indices 10..59).
  await app.scroll("id:listing-method-account.acceptAuthorization", 100);
  expect(app.shows("id:listing-method-account.createTheme")).toBe(true);
  expect(app.shows("id:listing-method-account.getWallPapers")).toBe(true);
  expect(app.shows("id:listing-method-account.getWebAuthorizations")).toBe(false);
  // "more" reveals one more page on top of the pulled page (up to index 109).
  await app.press("id:more-0");
  expect(app.shows("id:listing-method-account.getWebAuthorizations")).toBe(true);
  expect(app.shows("id:listing-method-account.updateBusinessLocation")).toBe(true);
  expect(app.shows("id:listing-method-account.updateBusinessWorkHours")).toBe(false);
  // The constructor column pulls independently.
  await app.scroll("id:listing-constructor-account.authorizationForm", 1000);
  expect(app.shows("id:listing-constructor-account.emailVerifiedLogin")).toBe(true);
  expect(app.shows("id:listing-constructor-auth.authorizationSignUpRequired")).toBe(true);
  expect(app.shows("id:listing-constructor-auth.codeTypeCall")).toBe(false);
});

test("home scroll position persists across a detail visit", async () => {
  const app = await open("../App.tsx", { platform: "linux", ...DESKTOP });
  const selector = "id:listing-method-account.acceptAuthorization";
  const y0 = app.layout(selector)!.y;
  await app.scroll(selector, 100);
  const y1 = app.layout(selector)!.y;
  expect(y1).toBeLessThan(y0 - 20);
  await app.type("label:Search the schema", "auth.sendCode");
  await app.keyboard.press("enter");
  expect(app.shows("id:hero-search")).toBe(false);
  await app.press("id:back");
  expect(app.shows("id:hero-search")).toBe(true);
  const y2 = app.layout(selector)!.y;
  expect(Math.abs(y2 - y1)).toBeLessThan(1.5);
});

test("playground note external link", async () => {
  const app = await open("../App.tsx", { platform: "linux", ...DESKTOP });
  await app.type("label:Search the schema", "account.getAccountTTL");
  await app.keyboard.press("enter");
  await app.press("text:Telegram for Devs");
  expect(app.openedUrls()).toContain("https://web.telegram.org/z/");
});

test("markdown rendering, styles and links", async () => {
  const doc = [
    "# Big Heading",
    "",
    "A paragraph with **bold** and *italic* and `snippet`.",
    "",
    "[external](https://example.com/docs)",
    "",
    "[internal](/method/account.getAccountTTL)",
    "",
    "> quoted text",
    "",
    "3. third",
    "4. fourth",
    "",
    "- bullet",
    "",
    "---",
    "",
    "```",
    "code line",
    "```",
  ].join("\n");
  const detail = JSON.stringify({
    found: true,
    kind: "method",
    name: "auth.sendCode",
    title: "auth.sendCode#00000000",
    params: [],
    resultType: "AccountDaysTTL",
    resultTypeActual: "AccountDaysTTL",
    doc,
    tableTitle: "Parameters",
    returnsWord: "Returns",
    emptyText: "This method has no fields.",
    constructors: [],
  });
  const app = await open("../App.tsx", {
    platform: "linux",
    ...DESKTOP,
    modules: { "tl-schema-explorer-native": { "SchemaApi.detail": detail } },
  });
  await app.type("label:Search the schema", "auth.sendCode");
  await app.keyboard.press("enter");
  const texts = app.texts();
  expect(texts).toContain("Big Heading");
  expect(texts).toContain("A paragraph with bold and italic and snippet.");
  expect(texts).toContain("external");
  expect(texts).toContain("internal");
  expect(texts).toContain("quoted text");
  expect(texts).toContain("3.");
  expect(texts).toContain("third");
  expect(texts).toContain("4.");
  expect(texts).toContain("fourth");
  expect(texts).toContain("•");
  expect(texts).toContain("bullet");
  expect(texts.some((t) => t.includes("code line"))).toBe(true);

  const heading = app.spanStyle("text:Big Heading");
  expect(heading.fontSize).toBe(24);
  expect(heading.fontWeight).toBe(700);
  expect(heading.lineHeight).toBe(36);
  expect(heading.color).toBe("#424242ff");
  expect(app.spanStyle("text:bold").fontWeight).toBe(700);
  expect(app.spanStyle("text:italic").italic).toBe(true);
  const codeStyle = app.spanStyle("text:snippet");
  expect(codeStyle.fontFamily).toBe("Fira Mono");
  expect(codeStyle.backgroundColor).toBe("#f5f5f5ff");
  const linkStyle = app.spanStyle("text:external");
  expect(linkStyle.color).toBe("#1e88e5ff");
  expect(linkStyle.underline).toBe(true);
  expect(app.spanStyle("id:md-link-1").underline).toBe(true);

  await app.press("text:external");
  expect(app.openedUrls()).toContain("https://example.com/docs");
  await app.press("text:internal");
  // Internal link pushed a history entry: back stays on detail, then home.
  await app.press("id:back");
  expect(app.shows("id:hero-search")).toBe(false);
  await app.press("id:back");
  expect(app.shows("id:hero-search")).toBe(true);
});

test("downloads call saveSchema", async () => {
  const calls: string[] = [];
  const app = await open("../App.tsx", {
    platform: "linux",
    ...DESKTOP,
    modules: {
      "tl-schema-explorer-native": {
        "SchemaApi.saveSchema": (name: string) => {
          calls.push(name);
          return name + ".saved";
        },
      },
    },
  });
  await app.press("id:schema.json");
  await app.press("id:schema.tl");
  expect(calls).toEqual(["schema.json", "schema.tl"]);
});
