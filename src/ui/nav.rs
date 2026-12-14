use std::sync::Arc;

use crate::schema::Schema;
use crate::schema::search::Kind;

/// One route of the app, mirroring the web app's $routeProvider paths.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Route {
    Home,
    Method(String),
    Constructor(String),
    Type(String),
}

impl Route {
    /// The kind of the route's target, for badges and lookups.
    pub fn kind(&self) -> Option<Kind> {
        match self {
            Route::Home => None,
            Route::Method(_) => Some(Kind::Method),
            Route::Constructor(_) => Some(Kind::Constructor),
            Route::Type(_) => Some(Kind::Type),
        }
    }

    pub fn name(&self) -> Option<&str> {
        match self {
            Route::Home => None,
            Route::Method(name) | Route::Constructor(name) | Route::Type(name) => Some(name),
        }
    }

    /// Builds the route for a search result, as the web app's
    /// `/${result.type}/${result.name}` did.
    pub fn from_search(kind: Kind, name: &str) -> Route {
        match kind {
            Kind::Method => Route::Method(name.to_string()),
            Kind::Constructor => Route::Constructor(name.to_string()),
            Kind::Type => Route::Type(name.to_string()),
        }
    }

    /// Parses an href as the web app's $routeProvider paths did:
    /// "/method/name", "/constructor/name" or "/type/name" (a query
    /// string is ignored); every other path is the home route.
    pub fn from_href(href: &str) -> Route {
        let path = href.split('?').next().unwrap_or("");
        if let Some(name) = path.strip_prefix("/method/") {
            Route::Method(name.to_string())
        } else if let Some(name) = path.strip_prefix("/constructor/") {
            Route::Constructor(name.to_string())
        } else if let Some(name) = path.strip_prefix("/type/") {
            Route::Type(name.to_string())
        } else {
            Route::Home
        }
    }
}

/// The browsing history with back/forward navigation, mirroring the
/// router's history stack.
#[derive(Clone, Debug)]
pub struct NavState {
    history: Vec<Route>,
    index: usize,
}

impl NavState {
    pub fn new() -> Self {
        NavState {
            history: vec![Route::Home],
            index: 0,
        }
    }

    pub fn current(&self) -> &Route {
        &self.history[self.index]
    }

    pub fn can_back(&self) -> bool {
        self.index > 0
    }

    pub fn can_forward(&self) -> bool {
        self.index + 1 < self.history.len()
    }

    /// The route go_back would show, without moving.
    pub fn peek_back(&self) -> Option<&Route> {
        if self.can_back() {
            Some(&self.history[self.index - 1])
        } else {
            None
        }
    }

    /// The route go_forward would show, without moving.
    pub fn peek_forward(&self) -> Option<&Route> {
        if self.can_forward() {
            Some(&self.history[self.index + 1])
        } else {
            None
        }
    }

    /// Pushes a route, truncating the forward history like every
    /// browser does.
    pub fn push(&mut self, route: Route) {
        self.history.truncate(self.index + 1);
        self.history.push(route);
        self.index = self.history.len() - 1;
    }

    pub fn back(&mut self) -> Option<&Route> {
        if self.can_back() {
            self.index -= 1;
            Some(self.current())
        } else {
            None
        }
    }

    pub fn forward(&mut self) -> Option<&Route> {
        if self.can_forward() {
            self.index += 1;
            Some(self.current())
        } else {
            None
        }
    }
}

/// The window title a route shows, as the web app's <title> did:
/// "name // TL-Schema Explorer" on detail pages.
pub fn route_title(schema: &Schema, route: &Route) -> String {
    let known = match route {
        Route::Home => return "TL-Schema Explorer".to_string(),
        Route::Method(name) => schema.find_method(name).is_some(),
        Route::Constructor(name) => schema.find_constructor(name).is_some(),
        Route::Type(name) => schema.find_type(name).is_some(),
    };
    match (known, route.name()) {
        (true, Some(name)) => format!("{} // TL-Schema Explorer", name),
        _ => "TL-Schema Explorer".to_string(),
    }
}

/// Resolves a route against the schema: the detail target it shows, or
/// None to fall back to the home page (the web app redirected unknown
/// routes home).
pub fn resolve<'a>(schema: &'a Arc<Schema>, route: &Route) -> Option<RouteTarget<'a>> {
    match route {
        Route::Home => None,
        Route::Method(name) => schema.find_method(name).map(RouteTarget::Method),
        Route::Constructor(name) => schema.find_constructor(name).map(RouteTarget::Constructor),
        Route::Type(name) => schema.find_type(name).map(RouteTarget::Type),
    }
}

/// What a detail page renders.
pub enum RouteTarget<'a> {
    Method(&'a crate::schema::Method),
    Constructor(&'a crate::schema::Constructor),
    Type(&'a crate::schema::TypeEntry),
}
