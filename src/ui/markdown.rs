use std::ops::Range;
use std::rc::Rc;

use gpui_kit::*;
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

use super::theme;

/// The in-app link callback: it receives the link's href.
type LinkCallback = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// Callback invoked when an in-app link (e.g. `/method/...`) inside
/// rendered markdown is clicked. External http(s) links are opened by
/// the renderer itself.
#[derive(Clone)]
pub struct LinkHandler(LinkCallback);

impl LinkHandler {
    pub fn new(f: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        LinkHandler(Rc::new(f))
    }
}

impl Default for LinkHandler {
    fn default() -> Self {
        LinkHandler(Rc::new(|_, _, _| {}))
    }
}

/// Renders a markdown document as a list of block elements, the web
/// app's markdown.View equivalent.
pub fn render_markdown(md: &str, links: &LinkHandler) -> Vec<AnyElement> {
    let blocks = parse_blocks(md);
    let mut id = 0usize;
    blocks
        .iter()
        .map(|block| render_block(block, links, &mut id))
        .collect()
}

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
    Heading(f32, Flat),
    Code(String),
    Quote(Vec<Block>),
    List {
        ordered: bool,
        start: u64,
        items: Vec<Vec<Block>>,
    },
    Rule,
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
        heading: Option<f32>,
    },
    Code(String),
}

/// Parses markdown into a block tree, with the default CommonMark
/// options the web app used.
fn parse_blocks(md: &str) -> Vec<Block> {
    let mut stack: Vec<Frame> = vec![Frame::Blocks(Vec::new())];

    for event in Parser::new(md) {
        match event {
            Event::Start(tag) => match tag {
                Tag::Paragraph => stack.push(Frame::Inline {
                    flat: Flat::default(),
                    flags: Flags::default(),
                    flags_stack: Vec::new(),
                    link_stack: Vec::new(),
                    heading: None,
                }),
                Tag::Heading { level, .. } => stack.push(Frame::Inline {
                    flat: Flat::default(),
                    flags: Flags::default(),
                    flags_stack: Vec::new(),
                    link_stack: Vec::new(),
                    heading: Some(heading_size(level)),
                }),
                Tag::CodeBlock(_) => stack.push(Frame::Code(String::new())),
                Tag::BlockQuote(_) => stack.push(Frame::Blocks(Vec::new())),
                Tag::List(start) => stack.push(Frame::List {
                    ordered: start.is_some(),
                    start: start.unwrap_or(1),
                    items: Vec::new(),
                }),
                Tag::Item => stack.push(Frame::Blocks(Vec::new())),
                Tag::Strong
                | Tag::Emphasis
                | Tag::Strikethrough
                | Tag::Superscript
                | Tag::Subscript => {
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
                    if let Some(Frame::Blocks(blocks)) = stack.pop() {
                        append_block(&mut stack, Block::Quote(blocks));
                    }
                }
                TagEnd::List(_) => {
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
                if let Some(Frame::Inline { flat, flags, .. }) = stack.last_mut() {
                    flat.leaf(&text, *flags);
                } else if let Some(Frame::Code(code)) = stack.last_mut() {
                    code.push_str(&text);
                }
            }
            Event::Code(text) => {
                if let Some(Frame::Inline { flat, flags, .. }) = stack.last_mut() {
                    let mut code_flags = *flags;
                    code_flags.code = true;
                    flat.leaf(&text, code_flags);
                }
            }
            Event::SoftBreak => {
                if let Some(Frame::Inline { flat, flags, .. }) = stack.last_mut() {
                    flat.leaf(" ", *flags);
                }
            }
            Event::HardBreak => {
                if let Some(Frame::Inline { flat, flags, .. }) = stack.last_mut() {
                    flat.leaf("\n", *flags);
                }
            }
            Event::Rule => append_block(&mut stack, Block::Rule),
            _ => {}
        }
    }

    match stack.pop() {
        Some(Frame::Blocks(blocks)) => blocks,
        _ => Vec::new(),
    }
}

fn heading_size(level: HeadingLevel) -> f32 {
    match level {
        HeadingLevel::H1 => 24.,
        HeadingLevel::H2 => 20.,
        HeadingLevel::H3 | HeadingLevel::H4 | HeadingLevel::H5 | HeadingLevel::H6 => 16.,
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

/// The base text style of a markdown block.
fn text_style(size: f32, color: Hsla, weight: FontWeight) -> TextStyle {
    TextStyle {
        font_size: px(size).into(),
        color,
        font_weight: weight,
        line_height: relative(1.5),
        ..Default::default()
    }
}

fn render_block(block: &Block, links: &LinkHandler, id: &mut usize) -> AnyElement {
    match block {
        Block::Paragraph(flat) => div()
            .mb_3()
            .child(render_inline(
                flat,
                text_style(16., theme::color(theme::COL_TEXT), FontWeight::default()),
                links,
                id,
            ))
            .into_any_element(),
        Block::Heading(size, flat) => div()
            .mt_4()
            .mb_3()
            .child(render_inline(
                flat,
                text_style(*size, theme::color(theme::COL_HEADING), FontWeight::BOLD),
                links,
                id,
            ))
            .into_any_element(),
        Block::Code(code) => div()
            .mb_3()
            .rounded_md()
            .bg(theme::color(theme::COL_BG))
            .px_3()
            .py_2()
            .font_family(theme::FONT_MONO)
            .text_sm()
            .text_color(theme::color(theme::COL_TEXT))
            .child(code.clone())
            .into_any_element(),
        Block::Quote(blocks) => div()
            .mb_3()
            .border_l_2()
            .border_color(theme::color(theme::COL_BORDER))
            .pl_3()
            .flex()
            .flex_col()
            .children(render_blocks(blocks, links, id))
            .into_any_element(),
        Block::List {
            ordered,
            start,
            items,
        } => div()
            .mb_3()
            .flex()
            .flex_col()
            .gap_1()
            .children(items.iter().enumerate().map(|(ix, item)| {
                let marker = if *ordered {
                    format!("{}.", start + ix as u64)
                } else {
                    "•".to_string()
                };
                div()
                    .flex()
                    .gap_2()
                    .child(
                        div()
                            .flex_shrink_0()
                            .min_w(px(18.))
                            .text_color(theme::color(theme::COL_TEXT))
                            .child(marker),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .children(render_blocks(item, links, id)),
                    )
            }))
            .into_any_element(),
        Block::Rule => div()
            .mb_3()
            .h_px()
            .w_full()
            .bg(theme::color(theme::COL_BORDER))
            .into_any_element(),
    }
}

fn render_blocks(blocks: &[Block], links: &LinkHandler, id: &mut usize) -> Vec<AnyElement> {
    blocks
        .iter()
        .map(|block| render_block(block, links, id))
        .collect()
}

/// Renders flattened inline content as a styled (and, when it contains
/// links, clickable) text element.
fn render_inline(flat: &Flat, base: TextStyle, links: &LinkHandler, id: &mut usize) -> AnyElement {
    if flat.text.is_empty() {
        return div().into_any_element();
    }
    let runs = build_runs(flat, &base);
    let styled = StyledText::new(flat.text.clone()).with_runs(runs);
    if flat.links.is_empty() {
        return styled.into_any_element();
    }
    *id += 1;
    let ranges: Vec<Range<usize>> = flat.links.iter().map(|(range, _)| range.clone()).collect();
    let urls: Vec<String> = flat.links.iter().map(|(_, url)| url.clone()).collect();
    let handler = links.0.clone();
    InteractiveText::new(SharedString::from(format!("md-link-{}", *id)), styled)
        .on_click(ranges, move |ix, window, cx| {
            let url = urls[ix].as_str();
            if url.starts_with("http://") || url.starts_with("https://") {
                cx.open_url(url);
            } else if url.starts_with('/') {
                handler(url, window, cx);
            }
        })
        .into_any_element()
}

/// Builds the text runs of flattened inline content: bold, italic,
/// inline code and link styling, coalescing adjacent equal runs.
fn build_runs(flat: &Flat, base: &TextStyle) -> Vec<TextRun> {
    let mut runs: Vec<TextRun> = Vec::new();
    for (range, flags) in &flat.spans {
        if range.is_empty() {
            continue;
        }
        let run = TextRun {
            len: range.len(),
            font: Font {
                family: if flags.code {
                    theme::FONT_MONO.into()
                } else {
                    base.font_family.clone()
                },
                features: base.font_features.clone(),
                fallbacks: base.font_fallbacks.clone(),
                weight: if flags.strong {
                    FontWeight::BOLD
                } else {
                    base.font_weight
                },
                style: if flags.emph {
                    FontStyle::Italic
                } else {
                    base.font_style
                },
            },
            color: if flags.link {
                theme::color(theme::COL_LINK)
            } else {
                base.color
            },
            background_color: if flags.code {
                Some(theme::color(theme::COL_BG))
            } else {
                None
            },
            underline: if flags.link {
                Some(UnderlineStyle {
                    thickness: px(1.),
                    color: Some(theme::color(theme::COL_LINK)),
                    wavy: false,
                })
            } else {
                None
            },
            strikethrough: None,
        };
        let coalesce = match runs.last() {
            Some(last) => {
                last.font.family == run.font.family
                    && last.font.weight == run.font.weight
                    && last.font.style == run.font.style
                    && last.color == run.color
                    && last.background_color == run.background_color
                    && last.underline == run.underline
            }
            None => false,
        };
        if coalesce {
            runs.last_mut().unwrap().len += run.len;
        } else {
            runs.push(run);
        }
    }
    runs
}
