pub mod detail;
pub mod header;
pub mod home;
pub mod markdown;
pub mod nav;
pub mod theme;

use std::sync::Arc;

use gpui_kit::*;

use crate::schema::Schema;
use detail::DetailView;
use home::HomeView;

/// The window's root view: the header above the current page, holding
/// the navigation state every page shares.
pub struct RootView {
    schema: Arc<Schema>,
    nav: nav::NavState,
    home: Entity<HomeView>,
    detail: Option<Entity<DetailView>>,
}

impl RootView {
    pub fn new(schema: Arc<Schema>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let root = cx.entity().downgrade();
        let home = cx.new(|cx| HomeView::new(schema.clone(), root, window, cx));
        RootView {
            schema,
            nav: nav::NavState::new(),
            home,
            detail: None,
        }
    }

    /// Creates the detail page a route shows, or None for the home
    /// page and unknown targets (the web app redirected those home).
    fn detail_entity(
        &self,
        route: &nav::Route,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Entity<DetailView>> {
        nav::resolve(&self.schema, route)?;
        let schema = self.schema.clone();
        let root = cx.entity().downgrade();
        let route = route.clone();
        Some(cx.new(|cx| DetailView::new(schema, root, route, window, cx)))
    }

    /// Pushes a route, as the web app's link clicks and search did.
    pub fn navigate(&mut self, route: nav::Route, window: &mut Window, cx: &mut Context<Self>) {
        let detail = self.detail_entity(&route, window, cx);
        self.nav.push(route.clone());
        self.detail = detail;
        self.set_title(&route, window);
        cx.notify();
    }

    /// Steps back in the history, as the header's back button did.
    pub fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(route) = self.nav.peek_back().cloned() else {
            return;
        };
        let detail = self.detail_entity(&route, window, cx);
        self.nav.back();
        self.detail = detail;
        self.set_title(self.nav.current(), window);
        cx.notify();
    }

    /// Steps forward in the history, as the header's forward button did.
    pub fn go_forward(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(route) = self.nav.peek_forward().cloned() else {
            return;
        };
        let detail = self.detail_entity(&route, window, cx);
        self.nav.forward();
        self.detail = detail;
        self.set_title(self.nav.current(), window);
        cx.notify();
    }

    fn set_title(&self, route: &nav::Route, window: &mut Window) {
        window.set_window_title(&nav::route_title(&self.schema, route));
    }
}

impl Render for RootView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page: AnyView = match &self.detail {
            Some(detail) => detail.clone().into(),
            None => self.home.clone().into(),
        };
        div()
            .size_full()
            .bg(theme::color(theme::COL_BG))
            .flex()
            .flex_col()
            .child(header::render_header(self, _window, cx))
            .child(page)
    }
}
