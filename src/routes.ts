import type { Kind } from "./native";

export type Route =
  | { kind: "home" }
  | { kind: Kind; name: string };

export const HOME_ROUTE: Route = { kind: "home" };

export function routeFromSearch(kind: Kind, name: string): Route {
  return { kind, name };
}

// Parses an href as the web app's route provider paths did:
// "/method/name", "/constructor/name" or "/type/name" (a query
// string is ignored); every other path is the home route.
export function routeFromHref(href: string): Route {
  const path = href.split("?")[0] ?? "";
  if (path.startsWith("/method/")) {
    return { kind: "method", name: path.slice("/method/".length) };
  }
  if (path.startsWith("/constructor/")) {
    return { kind: "constructor", name: path.slice("/constructor/".length) };
  }
  if (path.startsWith("/type/")) {
    return { kind: "type", name: path.slice("/type/".length) };
  }
  return HOME_ROUTE;
}
