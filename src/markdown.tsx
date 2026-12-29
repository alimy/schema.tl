import { Text, View } from "nsh";
import type { TextStyle } from "nsh";
import type { InlineAst, MarkdownBlock } from "./native";
import type { Route } from "./routes";
import { routeFromHref } from "./routes";
import {
  COL_BG,
  COL_BORDER,
  COL_HEADING,
  COL_LINK,
  COL_TEXT,
  FONT_MONO,
} from "./theme";
import { openExternalUrl } from "./widgets";

interface InlinePiece {
  text: string;
  strong: boolean;
  emph: boolean;
  code: boolean;
  link: string | null;
}

interface RenderCtx {
  linkId: number;
}

function splitInline(inline: InlineAst): InlinePiece[] {
  const text = inline.text;
  if (text.length === 0) return [];
  const spans = Array.isArray(inline.spans) ? inline.spans : [];
  const links = Array.isArray(inline.links) ? inline.links : [];
  const bounds: number[] = [0, text.length];
  for (const s of spans) {
    if (s.start > 0 && s.start < text.length) bounds.push(s.start);
    if (s.end > 0 && s.end < text.length) bounds.push(s.end);
  }
  for (const l of links) {
    if (l.start > 0 && l.start < text.length) bounds.push(l.start);
    if (l.end > 0 && l.end < text.length) bounds.push(l.end);
  }
  bounds.sort((a, b) => a - b);
  const unique: number[] = [];
  for (const b of bounds) {
    if (unique.length === 0 || unique[unique.length - 1] !== b) unique.push(b);
  }
  const pieces: InlinePiece[] = [];
  for (let i = 0; i + 1 < unique.length; i++) {
    const a = unique[i];
    const b = unique[i + 1];
    if (b <= a) continue;
    const span = spans.find((s) => s.start <= a && s.end >= b);
    const link = links.find((l) => l.start <= a && l.end >= b);
    const piece: InlinePiece = {
      text: text.slice(a, b),
      strong: span ? span.strong === true : false,
      emph: span ? span.emph === true : false,
      code: span ? span.code === true : false,
      link: link ? link.url : null,
    };
    const prev = pieces.length > 0 ? pieces[pieces.length - 1] : null;
    if (
      prev &&
      prev.strong === piece.strong &&
      prev.emph === piece.emph &&
      prev.code === piece.code &&
      prev.link === piece.link
    ) {
      prev.text += piece.text;
    } else {
      pieces.push(piece);
    }
  }
  return pieces;
}

function pieceStyle(piece: InlinePiece): TextStyle {
  const style: TextStyle = {};
  if (piece.strong) style.fontWeight = "bold";
  if (piece.emph) style.fontStyle = "italic";
  if (piece.code) {
    style.fontFamily = FONT_MONO;
    style.backgroundColor = COL_BG;
  }
  if (piece.link) {
    style.color = COL_LINK;
    style.textDecorationLine = "underline";
    style.textDecorationColor = COL_LINK;
  }
  return style;
}

function followLink(url: string, onNavigate: (route: Route) => void) {
  if (url.startsWith("http://") || url.startsWith("https://")) {
    openExternalUrl(url);
  } else if (url.startsWith("/")) {
    onNavigate(routeFromHref(url));
  }
}

function renderInlineNode(
  inline: InlineAst,
  baseStyle: TextStyle,
  ctx: RenderCtx,
  onNavigate: (route: Route) => void,
) {
  if (inline.text.length === 0) return null;
  const pieces = splitInline(inline);
  const links = Array.isArray(inline.links) ? inline.links : [];
  let inlineId = 0;
  if (links.length > 0) {
    ctx.linkId += 1;
    inlineId = ctx.linkId;
  }
  let linkOrdinal = 0;
  return (
    <Text style={baseStyle}>
      {pieces.map((piece) => {
        if (!piece.link) {
          return <Text style={pieceStyle(piece)}>{piece.text}</Text>;
        }
        linkOrdinal += 1;
        const linkTestId =
          inlineId > 0
            ? linkOrdinal === 1
              ? "md-link-" + inlineId
              : "md-link-" + inlineId + "-" + linkOrdinal
            : undefined;
        return (
          <Text
            testID={linkTestId}
            style={pieceStyle(piece)}
            onPress={() => followLink(piece.link as string, onNavigate)}
          >
            {piece.text}
          </Text>
        );
      })}
    </Text>
  );
}

function renderBlocks(
  blocks: MarkdownBlock[],
  ctx: RenderCtx,
  onNavigate: (route: Route) => void,
): any[] {
  return blocks.map((block) => renderBlock(block, ctx, onNavigate));
}

function renderBlock(
  block: MarkdownBlock,
  ctx: RenderCtx,
  onNavigate: (route: Route) => void,
): any {
  switch (block.type) {
    case "paragraph":
      return (
        <View style={{ width: "100%", marginBottom: 12 }}>
          {renderInlineNode(
            block.inline,
            { fontSize: 16, lineHeight: 24, color: COL_TEXT },
            ctx,
            onNavigate,
          )}
        </View>
      );
    case "heading": {
      const size = block.size > 0 ? block.size : 16;
      return (
        <View style={{ width: "100%", marginTop: 16, marginBottom: 12 }}>
          {renderInlineNode(
            block.inline,
            {
              fontSize: size,
              lineHeight: size * 1.5,
              color: COL_HEADING,
              fontWeight: "bold",
            },
            ctx,
            onNavigate,
          )}
        </View>
      );
    }
    case "code":
      return (
        <View
          style={{
            marginBottom: 12,
            borderRadius: 6,
            backgroundColor: COL_BG,
            paddingHorizontal: 12,
            paddingVertical: 8,
            alignSelf: "flex-start",
            maxWidth: "100%",
          }}
        >
          <Text
            style={{
              fontFamily: FONT_MONO,
              fontSize: 14,
              lineHeight: 21,
              color: COL_TEXT,
            }}
          >
            {block.text}
          </Text>
        </View>
      );
    case "quote":
      return (
        <View
          style={{
            width: "100%",
            marginBottom: 12,
            borderLeftWidth: 2,
            borderLeftColor: COL_BORDER,
            paddingLeft: 12,
            display: "flex",
            flexDirection: "column",
            alignItems: "stretch",
          }}
        >
          {renderBlocks(block.blocks, ctx, onNavigate)}
        </View>
      );
    case "list": {
      const start = block.start;
      const items = block.items;
      return (
        <View
          style={{
            width: "100%",
            marginBottom: 12,
            display: "flex",
            flexDirection: "column",
            gap: 4,
          }}
        >
          {items.map((item, ix) => (
            <View
              style={{
                width: "100%",
                display: "flex",
                flexDirection: "row",
                alignItems: "flex-start",
                gap: 8,
              }}
            >
              <Text
                style={{
                  flexShrink: 0,
                  minWidth: 18,
                  fontSize: 16,
                  lineHeight: 24,
                  color: COL_TEXT,
                }}
              >
                {block.ordered ? start + ix + "." : "•"}
              </Text>
              <View
                style={{
                  flex: 1,
                  minWidth: 0,
                  display: "flex",
                  flexDirection: "column",
                  alignItems: "stretch",
                }}
              >
                {renderBlocks(item, ctx, onNavigate)}
              </View>
            </View>
          ))}
        </View>
      );
    }
    case "rule":
      return (
        <View
          style={{
            width: "100%",
            height: 1,
            marginBottom: 12,
            backgroundColor: COL_BORDER,
          }}
        />
      );
    default:
      return null;
  }
}

export function Markdown(props: {
  blocks: MarkdownBlock[];
  onNavigate: (route: Route) => void;
}) {
  const ctx: RenderCtx = { linkId: 0 };
  return (
    <View
      style={{
        width: "100%",
        display: "flex",
        flexDirection: "column",
        alignItems: "stretch",
      }}
    >
      {renderBlocks(props.blocks, ctx, props.onNavigate)}
    </View>
  );
}
