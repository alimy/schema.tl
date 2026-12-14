use std::collections::HashMap;
use std::sync::Arc;

use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use super::RootView;
use super::markdown::{LinkHandler, render_markdown};
use super::nav::{self, Route};
use super::theme;
use crate::schema::playground::{InputKind, actual_type, build_example, input_kind_of};
use crate::schema::search::Kind;
use crate::schema::{Param, Schema, TypeEntry, to_hex};

/// A method, constructor or type page, mirroring
/// legacy-go/internal/uiapp/detail.go: the title with its hex id, the
/// documentation, the parameters table with live inputs feeding the
/// playground example, or the constructors table of a type.
pub struct DetailView {
    schema: Arc<Schema>,
    root: WeakEntity<RootView>,
    route: Route,
    kind: Kind,
    name: String,
    params: Vec<Param>,
    inputs: HashMap<String, Entity<InputState>>,
    bools: HashMap<String, bool>,
    _subscriptions: Vec<Subscription>,
}

impl DetailView {
    pub fn new(
        schema: Arc<Schema>,
        root: WeakEntity<RootView>,
        route: Route,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let kind = route.kind().unwrap_or(Kind::Type);
        let name = route.name().unwrap_or_default().to_string();
        let params: Vec<Param> = match nav::resolve(&schema, &route) {
            Some(nav::RouteTarget::Method(m)) => m.params.clone(),
            Some(nav::RouteTarget::Constructor(c)) => c.params.clone(),
            _ => Vec::new(),
        };

        // One input state per parameter, read by the playground binding.
        let mut inputs = HashMap::new();
        let mut bools = HashMap::new();
        let mut subscriptions = Vec::new();
        for p in &params {
            match input_kind_of(&p.ty) {
                InputKind::Checkbox => {
                    bools.insert(p.name.clone(), false);
                }
                InputKind::Text | InputKind::Number => {
                    let state = cx.new(|cx| InputState::new(window, cx));
                    subscriptions.push(cx.observe(&state, |_, _, cx| cx.notify()));
                    inputs.insert(p.name.clone(), state);
                }
                InputKind::None => {}
            }
        }

        DetailView {
            schema,
            root,
            route,
            kind,
            name,
            params,
            inputs,
            bools,
            _subscriptions: subscriptions,
        }
    }

    /// The method page.
    fn method_page(
        &self,
        m: &crate::schema::Method,
        links: &LinkHandler,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.detail_page(
            Kind::Method,
            &format!("{}#{}", m.method, to_hex(m.id)),
            &m.params,
            &m.ty,
            "Parameters",
            "Returns",
            "This method has no fields.",
            &self.schema.doc("methods", &m.method),
            links,
            cx,
        )
    }

    /// The constructor page.
    fn constructor_page(
        &self,
        c: &crate::schema::Constructor,
        links: &LinkHandler,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.detail_page(
            Kind::Constructor,
            &format!("{}#{}", c.predicate, to_hex(c.id)),
            &c.params,
            &c.ty,
            "Fields",
            "Constructs",
            "This constructor has no fields.",
            &self.schema.doc("constructors", &c.predicate),
            links,
            cx,
        )
    }

    /// The type page: the title with its T badge and the table of its
    /// constructors.
    fn type_page(&self, t: &TypeEntry, _links: &LinkHandler) -> AnyElement {
        page_column()
            .child(self.page_title(Kind::Type, &t.name))
            .child(h2("Constructors"))
            .child(self.constructor_table(&t.constructors))
            .into_any_element()
    }

    /// The shared layout of the method and constructor pages.
    #[allow(clippy::too_many_arguments)]
    fn detail_page(
        &self,
        kind: Kind,
        title: &str,
        params: &[Param],
        result_type: &str,
        table_title: &str,
        returns_word: &str,
        empty_text: &str,
        doc: &str,
        links: &LinkHandler,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let is_method = kind == Kind::Method;
        let table = if params.is_empty() {
            plain16(empty_text).into_any_element()
        } else {
            self.params_table(params, is_method, cx).into_any_element()
        };
        let code = self.code_block(cx);
        page_column()
            .child(self.page_title(kind, title))
            .when(!doc.is_empty(), |el| {
                el.children(render_markdown(doc, links))
            })
            .child(h2(table_title))
            .child(table)
            // "Returns <link>" / "Constructs <link>".
            .child(self.returns_line(result_type, returns_word))
            .child(h2("Example (beta)"))
            .when(!params.is_empty(), |el| {
                el.child(
                    plain16("Type values in the table above to update the example below.")
                        .mb(px(10.)),
                )
            })
            .child(div().mb(px(14.)).child(self.note_paragraph()))
            .child(code)
            .into_any_element()
    }

    /// The h1: the kind badge beside the monospace title, centered on
    /// the title's line with the web app's 10px gap.
    fn page_title(&self, kind: Kind, title: &str) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .mb(px(10.))
            .child(theme::badge(kind, 30., 22.))
            .child(
                div()
                    .font_family(theme::FONT_MONO)
                    .text_size(px(32.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::color(theme::COL_TEXT))
                    .child(title.to_string()),
            )
    }

    /// The Name/Type/Value table with a live input per parameter,
    /// mirroring the web app's input types. On method pages the flags
    /// parameter's input is hidden, as the web app's ng-show did.
    fn params_table(&self, params: &[Param], is_method: bool, cx: &mut Context<Self>) -> Div {
        let rows: Vec<Div> = params
            .iter()
            .map(|p| self.param_row(p, is_method, cx))
            .collect();
        div()
            .w_full()
            .child(
                div()
                    .w_full()
                    .flex()
                    .child(th("Name", Some(px(220.))))
                    .child(th("Type", Some(px(260.))))
                    .child(th("Value", None)),
            )
            .children(rows)
    }

    /// One parameters table row: the name, the type linking to its
    /// type page, and the live input of the value.
    fn param_row(&self, param: &Param, is_method: bool, cx: &mut Context<Self>) -> Div {
        let root = self.root.clone();
        let href = format!("/type/{}", actual_type(&param.ty));
        let weak = cx.entity().downgrade();
        let value = self.value_cell(param, is_method, weak);
        div()
            .w_full()
            .flex()
            .border_t_1()
            .border_color(theme::color(theme::COL_BORDER))
            .child(
                div()
                    .w(px(220.))
                    .p(px(10.))
                    .text_size(px(16.))
                    .text_color(theme::color(theme::COL_TEXT))
                    .child(param.name.clone()),
            )
            .child(
                div()
                    .id(format!("type-link-{}", param.name))
                    .w(px(260.))
                    .p(px(10.))
                    .cursor_pointer()
                    .text_size(px(16.))
                    .text_color(theme::color(theme::COL_LINK))
                    .child(param.ty.clone())
                    .on_click(move |_event, window, cx| {
                        navigate_href(&root, &href, window, cx);
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .p(px(10.))
                    .when_some(value, |el, cell| el.child(cell)),
            )
    }

    /// The value cell's input: a check box with the parameter's name
    /// as its label for Bool, a text input for string/bytes and
    /// numbers; empty for the hidden flags parameter and parameter
    /// types without an input.
    fn value_cell(
        &self,
        param: &Param,
        is_method: bool,
        weak: WeakEntity<Self>,
    ) -> Option<AnyElement> {
        if is_method && param.name == "flags" {
            return None; // ng-show="param.name !== 'flags'"
        }
        match input_kind_of(&param.ty) {
            InputKind::Checkbox => {
                let checked = *self.bools.get(&param.name).unwrap_or(&false);
                let name = param.name.clone();
                Some(
                    Checkbox::new(format!("param-{}", name))
                        .checked(checked)
                        .label(name.clone())
                        .on_change({
                            let weak = weak;
                            let name = name.clone();
                            move |checked: &bool, _window, cx| {
                                if let Some(view) = weak.upgrade() {
                                    view.update(cx, |view, cx| {
                                        view.bools.insert(name.clone(), *checked);
                                        cx.notify();
                                    });
                                }
                            }
                        })
                        .into_any_element(),
                )
            }
            InputKind::Text | InputKind::Number => {
                let state = self.inputs.get(&param.name)?.clone();
                Some(
                    Input::new(&state)
                        .appearance(false)
                        .aria_label(param.name.clone())
                        .w_full()
                        .max_w(px(220.))
                        .h_auto()
                        .text_size(px(16.))
                        .py(px(6.))
                        .px(px(10.))
                        .bg(theme::color(theme::COL_WHITE))
                        .rounded(px(5.))
                        .border_1()
                        .border_color(theme::color(theme::COL_BORDER))
                        .text_color(theme::color(theme::COL_TEXT))
                        .into_any_element(),
                )
            }
            InputKind::None => None,
        }
    }

    /// "Returns <link>" / "Constructs <link>".
    fn returns_line(&self, result_type: &str, returns_word: &str) -> impl IntoElement {
        let root = self.root.clone();
        let href = format!("/type/{}", actual_type(result_type));
        div()
            .mt(px(24.))
            .mb(px(8.))
            .flex()
            .items_center()
            .child(
                div()
                    .text_size(px(20.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::color(theme::COL_TEXT))
                    .child(format!("{} ", returns_word)),
            )
            .child(
                div()
                    .id("returns-link")
                    .cursor_pointer()
                    .text_size(px(20.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::color(theme::COL_LINK))
                    .child(result_type.to_string())
                    .on_click(move |_event, window, cx| {
                        navigate_href(&root, &href, window, cx);
                    }),
            )
    }

    /// The playground note with its external link, as one styled text.
    fn note_paragraph(&self) -> impl IntoElement {
        const PREFIX: &str = "You can use this example in the API Playground at ";
        const LINK_TEXT: &str = "Telegram for Devs";
        const MIDDLE: &str = ". ";
        const BOLD_PART: &str = "Please note";
        const REST: &str = " that only primitive types (such as numbers and strings) are supported. You will need to go to other constructors' pages to build them.";
        let full = format!("{}{}{}{}{}", PREFIX, LINK_TEXT, MIDDLE, BOLD_PART, REST);

        let base = TextStyle {
            font_size: px(16.).into(),
            color: theme::color(theme::COL_TEXT),
            ..Default::default()
        };

        let bold = TextStyle {
            font_weight: FontWeight::BOLD,
            ..base.clone()
        };

        let link_style = TextStyle {
            color: theme::color(theme::COL_LINK),
            ..base.clone()
        };

        let run = |len: usize, style: &TextStyle, underline: bool| TextRun {
            len,
            font: Font {
                family: style.font_family.clone(),
                features: style.font_features.clone(),
                fallbacks: style.font_fallbacks.clone(),
                weight: style.font_weight,
                style: style.font_style,
            },
            color: style.color,
            background_color: None,
            underline: underline.then(|| UnderlineStyle {
                thickness: px(1.),
                color: Some(theme::color(theme::COL_LINK)),
                wavy: false,
            }),
            strikethrough: None,
        };

        let link_start = PREFIX.len();
        let runs = vec![
            run(PREFIX.len(), &base, false),
            run(LINK_TEXT.len(), &link_style, true),
            run(MIDDLE.len(), &base, false),
            run(BOLD_PART.len(), &bold, false),
            run(REST.len(), &base, false),
        ];
        InteractiveText::new(
            SharedString::from("playground-note"),
            StyledText::new(full).with_runs(runs),
        )
        .on_click(
            // on_click requires a Vec of ranges; the note has one link.
            #[allow(clippy::single_range_in_vec_init)]
            [link_start..link_start + LINK_TEXT.len()].into(),
            |_, _, cx| {
                cx.open_url("https://web.telegram.org/z/");
            },
        )
    }

    /// The playground JSON in the white code card, its lines recolored
    /// in the Visual Studio 2015 theme as the output changes.
    fn code_block(&self, cx: &Context<Self>) -> impl IntoElement {
        let text_vals: HashMap<String, String> = self
            .inputs
            .iter()
            .map(|(name, state)| (name.clone(), state.read(cx).value().to_string()))
            .collect();
        let bool_vals = self.bools.clone();
        let json = build_example(self.kind, &self.name, &self.params, &text_vals, &bool_vals);

        div()
            .w_full()
            .bg(theme::color(theme::COL_CODE_BG))
            .rounded(px(5.))
            .border_1()
            .border_color(theme::color(theme::COL_BORDER))
            .p(px(16.))
            .font_family(theme::FONT_MONO)
            .text_size(px(14.))
            .text_color(theme::color(theme::COL_CODE_TEXT))
            .child(
                div()
                    .w_full()
                    .overflow_x_scrollbar()
                    .flex()
                    .flex_col()
                    .children(code_lines(&json)),
            )
    }

    /// The single-column table of a type's constructors.
    fn constructor_table(&self, predicates: &[String]) -> impl IntoElement {
        let root = self.root.clone();
        div()
            .w_full()
            .child(
                div()
                    .w_full()
                    .p(px(10.))
                    .text_size(px(16.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::color(theme::COL_TEXT))
                    .child("Predicate"),
            )
            .children(predicates.iter().map(|p| {
                let root = root.clone();
                let href = format!("/constructor/{}", p);
                div()
                    .id(format!("constructor-link-{}", p))
                    .w_full()
                    .p(px(10.))
                    .border_t_1()
                    .border_color(theme::color(theme::COL_BORDER))
                    .cursor_pointer()
                    .text_size(px(16.))
                    .text_color(theme::color(theme::COL_LINK))
                    .child(p.clone())
                    .on_click(move |_event, window, cx| {
                        navigate_href(&root, &href, window, cx);
                    })
            }))
    }
}

impl Render for DetailView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let links = LinkHandler::new({
            let root = self.root.clone();
            move |href, window, cx| {
                let root = root.clone();
                navigate_href(&root, href, window, cx);
            }
        });
        let page: AnyElement = match nav::resolve(&self.schema, &self.route) {
            Some(nav::RouteTarget::Method(m)) => self.method_page(m, &links, cx),
            Some(nav::RouteTarget::Constructor(c)) => self.constructor_page(c, &links, cx),
            Some(nav::RouteTarget::Type(t)) => self.type_page(t, &links),
            None => div().into_any_element(),
        };
        div().flex_1().min_h_0().overflow_y_scrollbar().child(page)
    }
}

/// Navigates the root view along an in-app href, as the web app's
/// links did.
pub fn navigate_href(root: &WeakEntity<RootView>, href: &str, window: &mut Window, cx: &mut App) {
    let route = Route::from_href(href);
    if let Some(view) = root.upgrade() {
        view.update(cx, |view, cx| view.navigate(route, window, cx));
    }
}

/// The page column: centered, with the web app's page paddings.
fn page_column() -> Div {
    div()
        .max_w(px(1100.))
        .w_full()
        .mx_auto()
        .my(px(24.))
        .px(px(24.))
        .flex()
        .flex_col()
        .items_start()
}

/// An h2 heading.
fn h2(text: &str) -> Div {
    div()
        .mt(px(32.))
        .mb(px(16.))
        .text_size(px(24.))
        .font_weight(FontWeight::BOLD)
        .text_color(theme::color(theme::COL_TEXT))
        .child(text.to_string())
}

/// A table header cell: bold, with the web app's 10px padding.
fn th(text: &str, width: Option<Pixels>) -> Div {
    div()
        .p(px(10.))
        .text_size(px(16.))
        .font_weight(FontWeight::BOLD)
        .text_color(theme::color(theme::COL_TEXT))
        .map(|el| match width {
            Some(w) => el.w(w),
            None => el.flex_1(),
        })
        .child(text.to_string())
}

/// A plain 16px body text.
fn plain16(text: &str) -> Div {
    div()
        .text_size(px(16.))
        .text_color(theme::color(theme::COL_TEXT))
        .child(text.to_string())
}

/// Renders the playground JSON line by line with the VS2015 colors.
fn code_lines(json: &str) -> Vec<AnyElement> {
    json.split('\n')
        .map(|line| {
            if line.trim_start().is_empty() {
                return div().child(" ").into_any_element();
            }
            let runs = code_runs(line);
            div()
                .flex_none()
                .whitespace_nowrap()
                .line_height(relative(1.4))
                .child(StyledText::new(line.to_string()).with_runs(runs))
                .into_any_element()
        })
        .collect()
}

/// Colors one line of playground JSON: keys dark blue, strings dark
/// red, numbers dark green and true/false/null blue, as the VS2015
/// theme did; leading spaces keep the two-space indents.
fn code_runs(line: &str) -> Vec<TextRun> {
    let trimmed = line.trim_start_matches(' ');
    let mut segs: Vec<(&str, Hsla)> = Vec::new();
    let indent_len = line.len() - trimmed.len();
    if indent_len > 0 {
        segs.push((&line[..indent_len], code_color(theme::COL_CODE_TEXT)));
    }
    if trimmed.starts_with('"')
        && let Some(idx) = trimmed.find("\": ")
    {
        // The key up to and including its closing quote, then ": ".
        segs.push((&trimmed[..idx + 1], code_color(theme::COL_CODE_KEY)));
        segs.push((": ", code_color(theme::COL_CODE_TEXT)));
        code_value_segments(&trimmed[idx + 3..], &mut segs);
        return code_runs_from_segments(segs);
    }
    code_value_segments(trimmed, &mut segs);
    code_runs_from_segments(segs)
}

/// Colors a JSON value fragment, dropping its trailing comma back onto
/// the default color.
fn code_value_segments<'a>(v: &'a str, segs: &mut Vec<(&'a str, Hsla)>) {
    let (value, comma) = match v.strip_suffix(',') {
        Some(rest) => (rest, ","),
        None => (v, ""),
    };
    let first = value.as_bytes().first().copied();
    let color = if first == Some(b'"') {
        code_color(theme::COL_CODE_STR)
    } else if matches!(first, Some(b'0'..=b'9') | Some(b'-')) {
        code_color(theme::COL_CODE_NUM)
    } else if value == "true" || value == "false" || value == "null" {
        code_color(theme::COL_CODE_LIT)
    } else {
        code_color(theme::COL_CODE_TEXT)
    };
    segs.push((value, color));
    if !comma.is_empty() {
        segs.push((comma, code_color(theme::COL_CODE_TEXT)));
    }
}

/// Turns colored segments into text runs of the mono font.
fn code_runs_from_segments(segs: Vec<(&str, Hsla)>) -> Vec<TextRun> {
    segs.into_iter()
        .map(|(text, color)| TextRun {
            len: text.len(),
            font: Font {
                family: theme::FONT_MONO.into(),
                ..Default::default()
            },
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        })
        .collect()
}

fn code_color(color: u32) -> Hsla {
    rgb(color).into()
}
