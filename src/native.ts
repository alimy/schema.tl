import { SchemaApi } from "tl-schema-explorer-native";

export type Kind = "method" | "constructor" | "type";

export interface SearchResult {
  kind: Kind;
  name: string;
}

export interface Catalog {
  methods: string[];
  constructors: string[];
  types: string[];
}

export type InputKind = "none" | "text" | "checkbox" | "number";

export interface ParamInfo {
  name: string;
  ty: string;
  inputKind: InputKind;
  actualType: string;
}

export interface DetailInfo {
  found: boolean;
  kind: string;
  name: string;
  title: string;
  params: ParamInfo[];
  resultType: string;
  resultTypeActual: string;
  doc: string;
  tableTitle: string;
  returnsWord: string;
  emptyText: string;
  constructors: string[];
}

export interface InlineSpan {
  start: number;
  end: number;
  strong: boolean;
  emph: boolean;
  code: boolean;
  link: boolean;
}

export interface InlineLink {
  start: number;
  end: number;
  url: string;
}

export interface InlineAst {
  text: string;
  spans: InlineSpan[];
  links: InlineLink[];
}

export type MarkdownBlock =
  | { type: "paragraph"; inline: InlineAst }
  | { type: "heading"; size: number; inline: InlineAst }
  | { type: "code"; text: string }
  | { type: "quote"; blocks: MarkdownBlock[] }
  | { type: "list"; ordered: boolean; start: number; items: MarkdownBlock[][] }
  | { type: "rule" };

const EMPTY_DETAIL: DetailInfo = {
  found: false,
  kind: "",
  name: "",
  title: "",
  params: [],
  resultType: "",
  resultTypeActual: "",
  doc: "",
  tableTitle: "",
  returnsWord: "",
  emptyText: "",
  constructors: [],
};

export function getLayer(): number {
  try {
    return SchemaApi.layer();
  } catch {
    return 0;
  }
}

let cachedCatalog: Catalog | null = null;

export function getCatalog(): Catalog {
  if (cachedCatalog) return cachedCatalog;
  try {
    const raw = JSON.parse(SchemaApi.catalog()) as Partial<Catalog>;
    cachedCatalog = {
      methods: Array.isArray(raw.methods) ? raw.methods : [],
      constructors: Array.isArray(raw.constructors) ? raw.constructors : [],
      types: Array.isArray(raw.types) ? raw.types : [],
    };
  } catch {
    cachedCatalog = { methods: [], constructors: [], types: [] };
  }
  return cachedCatalog;
}

export function randomMethodName(): string {
  try {
    return SchemaApi.randomMethodName();
  } catch {
    return "";
  }
}

export function searchSchema(term: string): SearchResult[] {
  if (term.length === 0) return [];
  try {
    const raw = JSON.parse(SchemaApi.search(term)) as unknown;
    if (!Array.isArray(raw)) return [];
    return raw.filter(
      (r): r is SearchResult =>
        !!r &&
        typeof r === "object" &&
        ((r as SearchResult).kind === "method" ||
          (r as SearchResult).kind === "constructor" ||
          (r as SearchResult).kind === "type") &&
        typeof (r as SearchResult).name === "string",
    );
  } catch {
    return [];
  }
}

export function getDetail(kind: Kind, name: string): DetailInfo {
  try {
    const raw = JSON.parse(SchemaApi.detail(kind, name)) as Partial<DetailInfo>;
    return {
      found: raw.found === true,
      kind: typeof raw.kind === "string" ? raw.kind : kind,
      name: typeof raw.name === "string" ? raw.name : name,
      title: typeof raw.title === "string" ? raw.title : "",
      params: Array.isArray(raw.params) ? raw.params : [],
      resultType: typeof raw.resultType === "string" ? raw.resultType : "",
      resultTypeActual:
        typeof raw.resultTypeActual === "string" ? raw.resultTypeActual : "",
      doc: typeof raw.doc === "string" ? raw.doc : "",
      tableTitle: typeof raw.tableTitle === "string" ? raw.tableTitle : "",
      returnsWord: typeof raw.returnsWord === "string" ? raw.returnsWord : "",
      emptyText: typeof raw.emptyText === "string" ? raw.emptyText : "",
      constructors: Array.isArray(raw.constructors) ? raw.constructors : [],
    };
  } catch {
    return { ...EMPTY_DETAIL, kind, name };
  }
}

export function getExample(
  kind: Kind,
  name: string,
  texts: Record<string, string>,
  bools: Record<string, boolean>,
): string {
  try {
    return SchemaApi.example(kind, name, JSON.stringify({ texts, bools }));
  } catch {
    return "{}";
  }
}

export function getRouteTitle(kind: Kind, name: string): string {
  try {
    return SchemaApi.routeTitle(kind, name);
  } catch {
    return "TL-Schema Explorer";
  }
}

export function parseMarkdown(md: string): MarkdownBlock[] {
  if (md.length === 0) return [];
  try {
    const raw = JSON.parse(SchemaApi.markdown(md)) as unknown;
    return Array.isArray(raw) ? (raw as MarkdownBlock[]) : [];
  } catch {
    return [];
  }
}
