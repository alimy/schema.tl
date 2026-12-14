use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::input::{Enter, Input, InputEvent, InputState, MoveDown, MoveUp};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use rand::seq::IndexedRandom;

use super::RootView;
use super::nav::Route;
use super::theme;
use crate::schema::Schema;
use crate::schema::search::{Kind, SearchResult};

/// The home page: the blue hero with the rotating-placeholder search
/// and its typeahead above the three-column index, mirroring
/// legacy-go/internal/uiapp/home.go.
pub struct HomeView {
    schema: Arc<Schema>,
    root: WeakEntity<RootView>,
    search: Entity<InputState>,
    typeahead_open: bool,
    selected: usize,
    visible: [usize; 3],
    methods_sorted: Rc<Vec<String>>,
    constr_sorted: Rc<Vec<String>>,
    types_sorted: Rc<Vec<String>>,
    typeahead_scroll: UniformListScrollHandle,
    listing_scrolls: [UniformListScrollHandle; 3],
    _timer: Task<()>,
    _subscriptions: Vec<Subscription>,
}

/// How many names a listing column starts with.
const LISTING_START: usize = 10;

/// How many names each pull-up or "more" click adds.
const LISTING_PAGE: usize = 50;

impl HomeView {
    pub fn new(
        schema: Arc<Schema>,
        root: WeakEntity<RootView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let placeholder = random_method_name(&schema);
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));

        let mut subscriptions = Vec::new();
        // Typing resets the selection and shows the dropdown; focusing
        // the input shows it too, as the web app's ng-focus did.
        subscriptions.push(cx.subscribe(&search, |home, _, event, cx| match event {
            InputEvent::Change => {
                home.selected = 0;
                home.typeahead_open = true;
                home.typeahead_scroll.scroll_to_item(0, ScrollStrategy::Top);
                cx.notify();
            }
            InputEvent::Focus => {
                home.typeahead_open = true;
                cx.notify();
            }
            _ => {}
        }));

        // Rotate the hero placeholder through random method names every
        // five seconds, as the web app's setInterval did.
        let timer = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(5)).await;
                if cx
                    .update(|window, cx| {
                        let _ = this.update(cx, |home, cx| {
                            let name = random_method_name(&home.schema);
                            home.search
                                .update(cx, |state, cx| state.set_placeholder(name, window, cx));
                        });
                    })
                    .is_err()
                {
                    break; // the window is gone
                }
            }
        });

        // Alphabetical name lists for the home columns (the web app's
        // orderBy filters).
        let mut methods_sorted = schema.method_names().to_vec();
        methods_sorted.sort();
        let mut constr_sorted = schema.predicate_names().to_vec();
        constr_sorted.sort();
        let mut types_sorted = schema.type_names().to_vec();
        types_sorted.sort();

        HomeView {
            schema,
            root,
            search,
            typeahead_open: false,
            selected: 0,
            visible: [LISTING_START; 3],
            methods_sorted: Rc::new(methods_sorted),
            constr_sorted: Rc::new(constr_sorted),
            types_sorted: Rc::new(types_sorted),
            typeahead_scroll: UniformListScrollHandle::new(),
            listing_scrolls: [
                UniformListScrollHandle::new(),
                UniformListScrollHandle::new(),
                UniformListScrollHandle::new(),
            ],
            _timer: timer,
            _subscriptions: subscriptions,
        }
    }

    /// The dropdown's items: the search results capped at 50, as the
    /// web app's limitTo:50 did; an empty term lists nothing.
    fn typeahead_results<C: AppContext>(&self, cx: &C) -> Vec<SearchResult> {
        let term = self
            .search
            .read_with(cx, |state, _| state.value().to_string());
        if term.is_empty() {
            return Vec::new();
        }
        let mut results = self.schema.search(&term);
        results.truncate(50);
        results
    }

    /// Navigates to a search result and resets the hero search, so
    /// that returning to the home page shows a fresh page, as the web
    /// app's goToResult did.
    fn go_to_result(&mut self, result: &SearchResult, window: &mut Window, cx: &mut Context<Self>) {
        self.typeahead_open = false;
        self.selected = 0;
        self.search
            .update(cx, |state, cx| state.set_value("", window, cx));
        let route = Route::from_search(result.kind, &result.name);
        if let Some(root) = self.root.upgrade() {
            root.update(cx, |view, cx| view.navigate(route, window, cx));
        }
    }

    /// The blue hero with the big search bar.
    fn hero(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .flex_shrink_0()
            .py(px(100.))
            .bg(theme::color(theme::COL_TOPBAR))
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .mb(px(40.))
                    .text_size(px(21.))
                    .text_color(theme::color(theme::COL_WHITE))
                    .child("Search for Telegram API methods, constructors, and types"),
            )
            .child(self.hero_search(cx))
    }

    /// The search input with the typeahead dropdown overlaying its
    /// bottom edge, as the web app's .hero-input did.
    fn hero_search(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let weak = cx.entity().downgrade();
        let up = weak.clone();
        let down = weak.clone();
        let enter = weak.clone();

        div()
            .id("hero-search")
            .relative()
            .w(px(500.))
            .flex()
            .flex_col()
            .items_start()
            // The arrow keys and Enter, as the web app's
            // my-arrow-up/my-arrow-down/my-enter directives did: the
            // selection is capped at 100 as the web app capped it,
            // though only 50 results show.
            .capture_action(move |_: &MoveUp, _window, cx| {
                if let Some(home) = up.upgrade() {
                    home.update(cx, |home, cx| {
                        if home.selected > 0 {
                            home.selected -= 1;
                        }
                        if home.typeahead_open {
                            home.typeahead_scroll
                                .scroll_to_item_strict(home.selected, ScrollStrategy::Center);
                        }
                        cx.notify();
                    });
                }
                cx.stop_propagation();
            })
            .capture_action(move |_: &MoveDown, _window, cx| {
                if let Some(home) = down.upgrade() {
                    home.update(cx, |home, cx| {
                        if home.selected < 100 {
                            home.selected += 1;
                        }
                        if home.typeahead_open {
                            home.typeahead_scroll
                                .scroll_to_item_strict(home.selected, ScrollStrategy::Center);
                        }
                        cx.notify();
                    });
                }
                cx.stop_propagation();
            })
            .capture_action(move |action: &Enter, window, cx| {
                if !Enter::is_primary(action) {
                    return;
                }
                if let Some(home) = enter.upgrade() {
                    home.update(cx, |home, cx| {
                        let results = home.typeahead_results(cx);
                        if let Some(result) = results.get(home.selected).cloned() {
                            home.go_to_result(&result, window, cx);
                        }
                    });
                }
                cx.stop_propagation();
            })
            .child(
                div()
                    .relative()
                    .w_full()
                    .child(
                        Input::new(&self.search)
                            .appearance(false)
                            .aria_label("Search the schema")
                            .w_full()
                            .h_auto()
                            .text_size(px(17.))
                            .pt(px(10.))
                            .pb(px(10.))
                            .pl(px(40.))
                            .pr(px(10.))
                            .bg(theme::color(theme::COL_WHITE))
                            .rounded(px(10.))
                            .text_color(theme::color(theme::COL_TEXT))
                            .shadow(theme::hero_input_shadow()),
                    )
                    .child(
                        svg()
                            .path("img/ic_search_black_24px.svg")
                            .size(px(20.))
                            .absolute()
                            .left(px(13.))
                            .top(px(12.))
                            .text_color(theme::color(0x000000)),
                    ),
            )
            .when(self.typeahead_open, |el| el.child(self.typeahead(cx)))
    }

    /// The dropdown of search results, its selected row following the
    /// arrow keys.
    fn typeahead(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let results = Rc::new(self.typeahead_results(cx));
        let count = results.len();
        let selected = self.selected;
        let scroll = self.typeahead_scroll.clone();
        let weak = cx.entity().downgrade();

        deferred(
            div()
                .absolute()
                .top(px(32.))
                .left_0()
                .w(px(500.))
                .max_h(px(310.))
                .pt(px(10.))
                .bg(theme::color(theme::COL_WHITE))
                .rounded_bl(px(10.))
                .rounded_br(px(10.))
                .overflow_hidden()
                .shadow(theme::typeahead_shadow())
                .child(
                    uniform_list("typeahead", count, move |visible, _window, _cx| {
                        visible
                            .map(|ix| {
                                let result = results[ix].clone();
                                let name = result.name.clone();
                                let kind = result.kind;
                                let is_selected = ix == selected;
                                let weak = weak.clone();
                                div()
                                    .id(("typeahead-row", ix))
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.))
                                    .py(px(15.))
                                    .px(px(10.))
                                    .when(is_selected, |el| {
                                        el.bg(theme::color(theme::COL_SELECTED))
                                    })
                                    .cursor_pointer()
                                    .on_click(move |_event, window, cx| {
                                        if let Some(home) = weak.upgrade() {
                                            home.update(cx, |home, cx| {
                                                home.go_to_result(&result, window, cx);
                                            });
                                        }
                                    })
                                    .child(theme::badge(kind, 20., 14.))
                                    .child(
                                        div()
                                            .text_size(px(16.))
                                            .text_color(theme::color(theme::COL_TEXT))
                                            .child(name),
                                    )
                                    .into_any_element()
                            })
                            .collect()
                    })
                    .track_scroll(&scroll)
                    .with_sizing_behavior(ListSizingBehavior::Infer)
                    .max_h(px(300.)),
                ),
        )
    }

    /// The three-column index of method, constructor and type names
    /// filling the page under the hero.
    fn listings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .max_w(px(900.))
            .mx_auto()
            .mt(px(30.))
            .mb(px(60.))
            .flex_1()
            .min_h_0()
            .flex()
            .items_stretch()
            .gap(px(30.))
            .child(self.listing_column(0, "METHODS", Kind::Method, &self.methods_sorted, cx))
            .child(self.listing_column(
                1,
                "CONSTRUCTORS",
                Kind::Constructor,
                &self.constr_sorted,
                cx,
            ))
            .child(self.listing_column(2, "TYPES", Kind::Type, &self.types_sorted, cx))
    }

    /// One of the three index columns: a heading with the column's
    /// total count and a virtualized list of the first names
    /// alphabetically that grows by a page every pull-up at its end or
    /// "more" click, as the web app's limitTo pagination did.
    fn listing_column(
        &self,
        index: usize,
        title: &'static str,
        kind: Kind,
        names: &Rc<Vec<String>>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let total = names.len();
        let visible = self.visible[index].min(total);
        let count = visible + usize::from(visible < total);
        let names = Rc::clone(names);
        let root = self.root.clone();
        let scroll = self.listing_scrolls[index].clone();
        let weak = cx.entity().downgrade();

        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .items_start()
            .on_scroll({
                let scroll = scroll.clone();
                let weak = weak.clone();
                move |event, window, cx| {
                    // Pull-up at the list's end loads another page, but
                    // only when the wheel rolls down, and only once the
                    // list is scrollable at all.
                    if scroll.is_scrolled_to_end() != Some(true)
                        || event.delta.pixel_delta(window.line_height()).y >= px(0.)
                    {
                        return;
                    }
                    if let Some(home) = weak.upgrade() {
                        home.update(cx, |home, cx| {
                            let visible = home.visible[index].min(total);
                            if visible < total {
                                home.visible[index] = visible + LISTING_PAGE;
                                cx.notify();
                            }
                        });
                    }
                }
            })
            .child(
                div()
                    .id(("listing-title", index))
                    .mb(px(12.))
                    .text_size(px(17.))
                    .font_weight(FontWeight::BLACK)
                    .text_color(theme::color(theme::COL_BLACK))
                    .tooltip(move |window, cx| {
                        Tooltip::new(format!("{} {}", total, kind_plural(kind))).build(window, cx)
                    })
                    .child(title),
            )
            .child(
                uniform_list(("listing", index), count, move |shown, _window, _cx| {
                    shown
                        .map(|ix| {
                            if ix < visible {
                                listing_row(&names, ix, kind, &root)
                            } else {
                                more_row(index, &weak)
                            }
                        })
                        .collect()
                })
                .track_scroll(&scroll)
                .with_sizing_behavior(ListSizingBehavior::Infer)
                .flex_1()
                .min_h_0()
                .w_full(),
            )
    }
}

impl Render for HomeView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(self.hero(cx))
            .child(self.listings(cx))
    }
}

/// The plural noun of a kind, for listing titles' hover tooltips.
fn kind_plural(kind: Kind) -> &'static str {
    match kind {
        Kind::Method => "Methods",
        Kind::Constructor => "Constructors",
        Kind::Type => "Types",
    }
}

/// The "more" row closing a listing column: a bold link shaped like a
/// name row that reveals the next page of names when clicked.
fn more_row(index: usize, weak: &WeakEntity<HomeView>) -> AnyElement {
    div()
        .id(("more", index))
        .w_full()
        .mb(px(8.))
        .cursor_pointer()
        .text_size(px(16.))
        .font_weight(FontWeight::BOLD)
        .text_color(theme::color(theme::COL_LINK))
        .child("more")
        .on_click({
            let weak = weak.clone();
            move |_event, _window, cx| {
                if let Some(home) = weak.upgrade() {
                    home.update(cx, |home, cx| {
                        home.visible[index] += LISTING_PAGE;
                        cx.notify();
                    });
                }
            }
        })
        .into_any_element()
}

/// One listing row: the name linking to its page, cut with an
/// ellipsis when wider than the column and showing the whole name on
/// hover.
fn listing_row(
    names: &Rc<Vec<String>>,
    ix: usize,
    kind: Kind,
    root: &WeakEntity<RootView>,
) -> AnyElement {
    let name = names[ix].clone();
    let route = Route::from_search(kind, &name);
    let root = root.clone();
    div()
        .id(format!("listing-{}-{}", kind.as_str(), name))
        .w_full()
        .mb(px(8.))
        .cursor_pointer()
        .text_size(px(16.))
        .text_color(theme::color(theme::COL_LINK))
        .truncate()
        .child(name.clone())
        .tooltip(move |window, cx| Tooltip::new(name.clone()).build(window, cx))
        .on_click(move |_event, window, cx| {
            if let Some(view) = root.upgrade() {
                view.update(cx, |view, cx| view.navigate(route.clone(), window, cx));
            }
        })
        .into_any_element()
}

/// A random method name for the hero input's placeholder, as the web
/// app picked one per page load and every 5s.
fn random_method_name(schema: &Schema) -> String {
    let names = schema.method_names();
    names.choose(&mut rand::rng()).cloned().unwrap_or_default()
}
