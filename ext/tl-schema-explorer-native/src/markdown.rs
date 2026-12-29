//! Parses Telegram-schema Markdown documentation with pulldown-cmark
//! and exports the block/inline AST as JSON for the TSX renderer.

use std::ops::Range;

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use serde::Serialize;

/// A parsed inline span: bold, italic, inline code or link.
#[derive(Clone, Copy, Default, PartialEq)]
struct Flags {
    strong: bool,
    emph: bool,
    code: bool,
    link: bool,
}

/// Flattened inline content: the plain text, per-leaf style flags, and
/// the clickable link ranges.
#[derive(Default)]
struct Flat {
    text: String,
    spans: Vec<(Range<usize>, Flags)>,
    links: Vec<(Range<usize>, String)>,
}

impl Flat {
    fn leaf(&mut self, text: &str, flags: Flags) {
        if text.is_empty() {
            return;
        }
        let start = self.text.len();
        self.text.push_str(text);
        self.spans.push((start..self.text.len(), flags));
    }
}

/// A parsed block-level node.
enum Block {
    Paragraph(Flat),
    /// Heading with its font size in pixels: 24/20/16 bold for h1-h3.
    Heading(u32, Flat),
    Code(String),
    Quote(Vec<Block>),
    List {
        ordered: bool,
        start: u64,
        items: Vec<Vec<Block>>,
    },
    Rule,
}

/// One inline text run range with its style flags, in UTF-16 offsets.
#[derive(Serialize)]
struct SpanAst {
    start: usize,
    end: usize,
    strong: bool,
    emph: bool,
    code: bool,
    link: bool,
}

/// One link range in the flattened inline text, in UTF-16 offsets.
#[derive(Serialize)]
struct LinkAst {
    start: usize,
    end: usize,
    url: String,
}

/// Flattened inline content of a paragraph or heading.
#[derive(Serialize)]
struct InlineAst {
    text: String,
    spans: Vec<SpanAst>,
    links: Vec<LinkAst>,
}

/// A block-level node exported to TSX.
#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum BlockAst {
    Paragraph {
        inline: InlineAst,
    },
    Heading {
        size: u32,
        inline: InlineAst,
    },
    Code {
        text: String,
    },
    Quote {
        blocks: Vec<BlockAst>,
    },
    List {
        ordered: bool,
        start: u64,
        items: Vec<Vec<BlockAst>>,
    },
    Rule,
}

/// Converts a byte offset at a char boundary to a UTF-16 code-unit offset.
fn utf16_offset(text: &str, byte: usize) -> usize {
    text[..byte].encode_utf16().count()
}

impl Flat {
    fn to_ast(&self) -> InlineAst {
        InlineAst {
            text: self.text.clone(),
            spans: self
                .spans
                .iter()
                .map(|(range, flags)| SpanAst {
                    start: utf16_offset(&self.text, range.start),
                    end: utf16_offset(&self.text, range.end),
                    strong: flags.strong,
                    emph: flags.emph,
                    code: flags.code,
                    link: flags.link,
                })
                .collect(),
            links: self
                .links
                .iter()
                .map(|(range, url)| LinkAst {
                    start: utf16_offset(&self.text, range.start),
                    end: utf16_offset(&self.text, range.end),
                    url: url.clone(),
                })
                .collect(),
        }
    }
}

fn block_to_ast(block: Block) -> BlockAst {
    match block {
        Block::Paragraph(flat) => BlockAst::Paragraph {
            inline: flat.to_ast(),
        },
        Block::Heading(size, flat) => BlockAst::Heading {
            size,
            inline: flat.to_ast(),
        },
        Block::Code(text) => BlockAst::Code { text },
        Block::Quote(blocks) => BlockAst::Quote {
            blocks: blocks.into_iter().map(block_to_ast).collect(),
        },
        Block::List {
            ordered,
            start,
            items,
        } => BlockAst::List {
            ordered,
            start,
            items: items
                .into_iter()
                .map(|item| item.into_iter().map(block_to_ast).collect())
                .collect(),
        },
        Block::Rule => BlockAst::Rule,
    }
}

/// The parser's stack frames.
enum Frame {
    Blocks(Vec<Block>),
    List {
        ordered: bool,
        start: u64,
        items: Vec<Vec<Block>>,
    },
    Inline {
        flat: Flat,
        flags: Flags,
        flags_stack: Vec<Flags>,
        link_stack: Vec<(usize, String)>,
        heading: Option<u32>,
        /// Set for the inline run implicit in a tight list item (which
        /// has no Paragraph event to open and close it).
        implicit: bool,
    },
    Code(String),
}

/// Makes the top frame an inline run when an inline event arrives
/// directly inside a block container (a tight list item).
fn ensure_inline(stack: &mut Vec<Frame>) -> bool {
    match stack.last() {
        Some(Frame::Inline { .. }) => true,
        Some(Frame::Blocks(_)) => {
            stack.push(Frame::Inline {
                flat: Flat::default(),
                flags: Flags::default(),
                flags_stack: Vec::new(),
                link_stack: Vec::new(),
                heading: None,
                implicit: true,
            });
            true
        }
        _ => false,
    }
}

/// Finishes an implicit tight-list-item inline run as a paragraph.
fn flush_implicit(stack: &mut Vec<Frame>) {
    let implicit = matches!(stack.last(), Some(Frame::Inline { implicit: true, .. }));
    if !implicit {
        return;
    }
    let Some(Frame::Inline { flat, .. }) = stack.pop() else {
        return;
    };
    if !flat.text.is_empty() {
        append_block(stack, Block::Paragraph(flat));
    }
}

fn new_inline(heading: Option<u32>) -> Frame {
    Frame::Inline {
        flat: Flat::default(),
        flags: Flags::default(),
        flags_stack: Vec::new(),
        link_stack: Vec::new(),
        heading,
        implicit: false,
    }
}

/// Parses markdown into a block tree, with the default CommonMark
/// options the web app used.
fn parse_blocks(md: &str) -> Vec<Block> {
    let mut stack: Vec<Frame> = vec![Frame::Blocks(Vec::new())];

    for event in Parser::new(md) {
        match event {
            Event::Start(tag) => match tag {
                Tag::Paragraph => {
                    flush_implicit(&mut stack);
                    stack.push(new_inline(None));
                }
                Tag::Heading { level, .. } => {
                    flush_implicit(&mut stack);
                    stack.push(new_inline(Some(heading_size(level))));
                }
                Tag::CodeBlock(_) => {
                    flush_implicit(&mut stack);
                    stack.push(Frame::Code(String::new()));
                }
                Tag::BlockQuote(_) => {
                    flush_implicit(&mut stack);
                    stack.push(Frame::Blocks(Vec::new()));
                }
                Tag::List(start) => {
                    flush_implicit(&mut stack);
                    stack.push(Frame::List {
                        ordered: start.is_some(),
                        start: start.unwrap_or(1),
                        items: Vec::new(),
                    });
                }
                Tag::Item => {
                    flush_implicit(&mut stack);
                    stack.push(Frame::Blocks(Vec::new()));
                }
                Tag::Strong
                | Tag::Emphasis
                | Tag::Strikethrough
                | Tag::Superscript
                | Tag::Subscript => {
                    ensure_inline(&mut stack);
                    if let Some(Frame::Inline {
                        flags, flags_stack, ..
                    }) = stack.last_mut()
                    {
                        flags_stack.push(*flags);
                        match tag {
                            Tag::Strong => flags.strong = true,
                            Tag::Emphasis => flags.emph = true,
                            Tag::Strikethrough | Tag::Superscript | Tag::Subscript => {}
                            _ => {}
                        }
                    }
                }
                Tag::Link { dest_url, .. } => {
                    ensure_inline(&mut stack);
                    if let Some(Frame::Inline {
                        flat,
                        flags,
                        flags_stack,
                        link_stack,
                        ..
                    }) = stack.last_mut()
                    {
                        link_stack.push((flat.text.len(), dest_url.to_string()));
                        flags_stack.push(*flags);
                        flags.link = true;
                    }
                }
                // Images render as their alt text; no inline image
                // loading in the docs.
                Tag::Image { .. } => {
                    ensure_inline(&mut stack);
                    if let Some(Frame::Inline {
                        flags, flags_stack, ..
                    }) = stack.last_mut()
                    {
                        flags_stack.push(*flags);
                        flags.link = false;
                    }
                }
                _ => {}
            },
            Event::End(end) => match end {
                TagEnd::Paragraph | TagEnd::Heading(_) => {
                    if let Some(Frame::Inline { flat, heading, .. }) = stack.pop() {
                        let block = match heading {
                            None => Block::Paragraph(flat),
                            Some(size) => Block::Heading(size, flat),
                        };
                        append_block(&mut stack, block);
                    }
                }
                TagEnd::CodeBlock => {
                    if let Some(Frame::Code(code)) = stack.pop() {
                        append_block(&mut stack, Block::Code(code));
                    }
                }
                TagEnd::BlockQuote(_) => {
                    flush_implicit(&mut stack);
                    if let Some(Frame::Blocks(blocks)) = stack.pop() {
                        append_block(&mut stack, Block::Quote(blocks));
                    }
                }
                TagEnd::List(_) => {
                    flush_implicit(&mut stack);
                    if let Some(Frame::List {
                        ordered,
                        start,
                        items,
                    }) = stack.pop()
                    {
                        append_block(
                            &mut stack,
                            Block::List {
                                ordered,
                                start,
                                items,
                            },
                        );
                    }
                }
                TagEnd::Item => {
                    flush_implicit(&mut stack);
                    if let Some(Frame::Blocks(blocks)) = stack.pop()
                        && let Some(Frame::List { items, .. }) = stack.last_mut()
                    {
                        items.push(blocks);
                    }
                }
                TagEnd::Strong
                | TagEnd::Emphasis
                | TagEnd::Strikethrough
                | TagEnd::Superscript
                | TagEnd::Subscript => {
                    if let Some(Frame::Inline {
                        flags, flags_stack, ..
                    }) = stack.last_mut()
                    {
                        *flags = flags_stack.pop().unwrap_or_default();
                    }
                }
                TagEnd::Link => {
                    if let Some(Frame::Inline {
                        flat,
                        flags,
                        flags_stack,
                        link_stack,
                        ..
                    }) = stack.last_mut()
                    {
                        if let Some((start, url)) = link_stack.pop() {
                            flat.links.push((start..flat.text.len(), url));
                        }
                        *flags = flags_stack.pop().unwrap_or_default();
                    }
                }
                TagEnd::Image => {
                    if let Some(Frame::Inline {
                        flags, flags_stack, ..
                    }) = stack.last_mut()
                    {
                        *flags = flags_stack.pop().unwrap_or_default();
                    }
                }
                _ => {}
            },
            Event::Text(text) => {
                if ensure_inline(&mut stack) {
                    if let Some(Frame::Inline { flat, flags, .. }) = stack.last_mut() {
                        flat.leaf(&text, *flags);
                    }
                } else if let Some(Frame::Code(code)) = stack.last_mut() {
                    code.push_str(&text);
                }
            }
            Event::Code(text) => {
                if ensure_inline(&mut stack)
                    && let Some(Frame::Inline { flat, flags, .. }) = stack.last_mut()
                {
                    let mut code_flags = *flags;
                    code_flags.code = true;
                    flat.leaf(&text, code_flags);
                }
            }
            Event::SoftBreak => {
                if ensure_inline(&mut stack)
                    && let Some(Frame::Inline { flat, flags, .. }) = stack.last_mut()
                {
                    flat.leaf(" ", *flags);
                }
            }
            Event::HardBreak => {
                if ensure_inline(&mut stack)
                    && let Some(Frame::Inline { flat, flags, .. }) = stack.last_mut()
                {
                    flat.leaf("\n", *flags);
                }
            }
            Event::Rule => {
                flush_implicit(&mut stack);
                append_block(&mut stack, Block::Rule);
            }
            _ => {}
        }
    }

    flush_implicit(&mut stack);
    match stack.pop() {
        Some(Frame::Blocks(blocks)) => blocks,
        _ => Vec::new(),
    }
}

fn heading_size(level: HeadingLevel) -> u32 {
    match level {
        HeadingLevel::H1 => 24,
        HeadingLevel::H2 => 20,
        HeadingLevel::H3 | HeadingLevel::H4 | HeadingLevel::H5 | HeadingLevel::H6 => 16,
    }
}

/// Appends a block to the frame on top of the stack, if any.
fn append_block(stack: &mut [Frame], block: Block) {
    match stack.last_mut() {
        Some(Frame::Blocks(blocks)) => blocks.push(block),
        Some(Frame::List { items, .. }) => {
            // Loose block directly inside a list: treat it as an item.
            items.push(vec![block]);
        }
        _ => {}
    }
}

/// Renders a markdown document to the JSON block AST.
pub fn render_ast_json(md: &str) -> String {
    let ast: Vec<BlockAst> = parse_blocks(md).into_iter().map(block_to_ast).collect();
    serde_json::to_string(&ast).expect("markdown AST always serializes")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn ast(md: &str) -> Value {
        serde_json::from_str(&render_ast_json(md)).expect("valid AST JSON")
    }

    #[test]
    fn empty_document_is_empty() {
        assert_eq!(ast(""), Value::Array(vec![]));
    }

    #[test]
    fn paragraph_inline_flags_and_links() {
        let v = ast("plain **bold** *em* `code` [site](https://example.com)");
        let blocks = v.as_array().unwrap();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0]["type"], "paragraph");
        let inline = &blocks[0]["inline"];
        assert_eq!(inline["text"], "plain bold em code site");
        let spans = inline["spans"].as_array().unwrap();
        let find = |text: &str| {
            // Find the span covering the given substring by char offsets.
            let full = inline["text"].as_str().unwrap();
            let byte_start = full.find(text).unwrap();
            let byte_end = byte_start + text.len();
            let u16_start = full[..byte_start].encode_utf16().count();
            let u16_end = full[..byte_end].encode_utf16().count();
            spans
                .iter()
                .find(|s| {
                    s["start"].as_u64() == Some(u16_start as u64)
                        && s["end"].as_u64() == Some(u16_end as u64)
                })
                .cloned()
                .unwrap_or_else(|| panic!("no span for {text:?}: {spans:?}"))
        };
        assert_eq!(find("bold")["strong"], true);
        assert_eq!(find("em")["emph"], true);
        assert_eq!(find("code")["code"], true);
        assert_eq!(find("site")["link"], true);
        let links = inline["links"].as_array().unwrap();
        assert_eq!(links.len(), 1);
        assert_eq!(links[0]["url"], "https://example.com");
        let full = inline["text"].as_str().unwrap();
        let start = full.find("site").unwrap();
        let s = full[..start].encode_utf16().count();
        let e = full[..start + "site".len()].encode_utf16().count();
        assert_eq!(links[0]["start"], s);
        assert_eq!(links[0]["end"], e);
    }

    #[test]
    fn unicode_offsets_are_utf16() {
        // Each CJK char is 1 UTF-16 unit and 3 UTF-8 bytes; 😀 is 2 UTF-16
        // units and 4 UTF-8 bytes.
        let v = ast("中文 😀 **加粗**");
        let inline = &v[0]["inline"];
        assert_eq!(inline["text"], "中文 😀 加粗");
        let spans = inline["spans"].as_array().unwrap();
        let bold = spans.iter().find(|s| s["strong"] == true).unwrap();
        assert_eq!(bold["start"], 6); // 2 + 1 + 2 + 1
        assert_eq!(bold["end"], 8);
        assert_eq!(inline["text"].as_str().unwrap().encode_utf16().count(), 8);
    }

    #[test]
    fn image_renders_alt_text_only() {
        let v = ast("before ![alt text](https://example.com/a.png) after");
        let inline = &v[0]["inline"];
        assert_eq!(inline["text"], "before alt text after");
        assert!(inline["links"].as_array().unwrap().is_empty());
        let spans = inline["spans"].as_array().unwrap();
        assert!(spans.iter().all(|s| s["link"] == false));
    }

    #[test]
    fn headings_code_quote_list_rule() {
        let md = "# Title\n\n## Sub\n\n### Small\n\n```\ncode line\n```\n\n> quoted **text**\n\n- one\n- two\n\n3. three\n4. four\n\n---\n";
        let v = ast(md);
        let blocks = v.as_array().unwrap();
        assert_eq!(blocks[0]["type"], "heading");
        assert_eq!(blocks[0]["size"], 24);
        assert_eq!(blocks[1]["type"], "heading");
        assert_eq!(blocks[1]["size"], 20);
        assert_eq!(blocks[2]["type"], "heading");
        assert_eq!(blocks[2]["size"], 16);
        let code = blocks.iter().find(|b| b["type"] == "code").unwrap();
        assert_eq!(code["text"], "code line\n");
        let quote = blocks.iter().find(|b| b["type"] == "quote").unwrap();
        assert_eq!(quote["blocks"].as_array().unwrap().len(), 1);
        assert_eq!(quote["blocks"][0]["type"], "paragraph");
        let lists: Vec<&Value> = blocks.iter().filter(|b| b["type"] == "list").collect();
        assert_eq!(lists.len(), 2);
        assert_eq!(lists[0]["ordered"], false);
        assert_eq!(lists[0]["items"].as_array().unwrap().len(), 2);
        assert_eq!(lists[0]["items"][0][0]["type"], "paragraph");
        assert_eq!(lists[0]["items"][0][0]["inline"]["text"], "one");
        assert_eq!(lists[0]["items"][1][0]["inline"]["text"], "two");
        assert_eq!(lists[1]["ordered"], true);
        assert_eq!(lists[1]["start"], 3);
        assert_eq!(lists[1]["items"].as_array().unwrap().len(), 2);
        assert_eq!(lists[1]["items"][0][0]["type"], "paragraph");
        assert_eq!(lists[1]["items"][0][0]["inline"]["text"], "three");
        assert_eq!(lists[1]["items"][1][0]["inline"]["text"], "four");
        assert!(blocks.iter().any(|b| b["type"] == "rule"));
    }
}
