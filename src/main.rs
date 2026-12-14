mod assets;
mod docs_embed;
mod schema;
mod ui;

use std::sync::Arc;

use gpui_kit::component::TitleBar;
use gpui_kit::*;

use crate::assets::AppAssets;
use crate::ui::RootView;

pub fn main() {
    gpui_kit::application().with_assets(AppAssets).run(|cx| {
        gpui_kit::init(cx);
        let schema = schema::load_embedded().expect("load embedded schema");
        let mut options = TitleBar::window_options();
        options.window_bounds = Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(1080.), px(800.)),
            cx,
        )));
        options.window_min_size = Some(size(px(700.), px(500.)));
        options.titlebar = Some(TitlebarOptions {
            title: Some("TL-Schema Explorer".into()),
            ..TitleBar::title_bar_options()
        });
        gpui_kit::open_window(options, cx, move |window, cx| {
            let schema = Arc::clone(&schema);
            cx.new(|cx| RootView::new(schema, window, cx))
        })
        .detach_and_log_err(cx);
    });
}
