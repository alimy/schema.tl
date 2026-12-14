use std::path::{Path, PathBuf};

use gpui_kit::assets::IconName;
use gpui_kit::base::h_flex;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, TitleBar};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use super::RootView;
use super::theme;
use crate::schema::LAYER;

/// Renders the blue top bar: a title-bar band with the back/forward
/// navigation beside the circular window controls, and the content
/// band below with the app name linking home and the schema.json /
/// schema.tl downloads, as legacy-go/internal/uiapp/header.go did.
pub fn render_header(
    view: &RootView,
    window: &mut Window,
    cx: &mut Context<RootView>,
) -> impl IntoElement {
    let can_back = view.nav.can_back();
    let can_forward = view.nav.can_forward();

    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .bg(theme::color(theme::COL_TOPBAR))
        .child(
            TitleBar::new()
                .window_controls(false)
                .bg(theme::color(theme::COL_TOPBAR))
                .border_b_0()
                .child(
                    h_flex()
                        .gap_1()
                        .child(history_button(
                            "back",
                            IconName::ChevronLeft,
                            "Back",
                            can_back,
                            cx.listener(|view, _event, window, cx| view.go_back(window, cx)),
                        ))
                        .child(history_button(
                            "forward",
                            IconName::ChevronRight,
                            "Forward",
                            can_forward,
                            cx.listener(|view, _event, window, cx| view.go_forward(window, cx)),
                        )),
                )
                .child(window_controls(window)),
        )
        .child(
            div()
                .window_control_area(WindowControlArea::Drag)
                .px(px(20.))
                .pb(px(20.))
                .child(
                    div()
                        .max_w(px(1100.))
                        .w_full()
                        .mx_auto()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(
                            div()
                                .id("home-link")
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .cursor_pointer()
                                .on_click(cx.listener(|view, _event, window, cx| {
                                    view.navigate(super::nav::Route::Home, window, cx)
                                }))
                                .child(img("img/telegram-plane.png").size(px(20.)).flex_shrink_0())
                                .child(
                                    div()
                                        .text_size(px(16.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme::color(theme::COL_WHITE))
                                        .child(format!("TL-Schema Explorer (Layer {})", LAYER)),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .items_center()
                                .justify_end()
                                .gap(px(15.))
                                .child(download_link("schema.json"))
                                .child(download_link("schema.tl")),
                        ),
                ),
        )
}

/// One of the title-bar navigation buttons, as mygo's historyButton: a
/// white chevron in a circular button with a faint white wash when
/// hovered or pressed, dimmed and inert when disabled.
fn history_button(
    id: &'static str,
    icon: IconName,
    label: &'static str,
    enabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .size(px(28.))
        .items_center()
        .justify_center()
        .rounded_full()
        .when(!enabled, |el| el.opacity(0.5))
        .when(enabled, |el| {
            el.cursor_pointer()
                .hover(|s| s.bg(theme::nav_hover()))
                .active(|s| s.bg(theme::nav_active()))
                .on_click(on_click)
        })
        .tooltip(move |window, cx| Tooltip::new(label).build(window, cx))
        .child(
            Icon::new(icon)
                .size(px(14.))
                .text_color(theme::color(theme::COL_WHITE)),
        )
}

/// The circular minimize, maximize/restore and close buttons at the
/// right of the title bar, replacing TitleBar's rectangular built-in
/// controls so their hover and press backgrounds are round too. Hidden
/// where the system draws its own controls (macOS traffic lights,
/// Linux server-side decorations).
fn window_controls(window: &mut Window) -> impl IntoElement {
    if cfg!(target_os = "macos") || cfg!(target_family = "wasm") {
        return h_flex();
    }
    #[cfg(target_os = "linux")]
    if !matches!(window.window_decorations(), Decorations::Client { .. }) {
        return h_flex();
    }
    let supported = window.window_controls();
    let maximized = window.is_maximized();
    h_flex()
        .gap_1()
        .pr(px(8.))
        .when(supported.minimize, |el| {
            el.child(window_button(
                "window-minimize",
                IconName::WindowMinimize,
                |window| window.minimize_window(),
            ))
        })
        .when(supported.maximize, |el| {
            el.child(if maximized {
                window_button("window-restore", IconName::WindowRestore, |window| {
                    window.zoom_window()
                })
                .into_any_element()
            } else {
                window_button("window-maximize", IconName::WindowMaximize, |window| {
                    window.zoom_window()
                })
                .into_any_element()
            })
        })
        .child(window_button(
            "window-close",
            IconName::WindowClose,
            |window| window.remove_window(),
        ))
}

/// One circular title-bar window control; the close button washes red
/// on hover and press, the others take the navigation buttons' white
/// washes.
fn window_button(
    id: &'static str,
    icon: IconName,
    on_click: impl Fn(&mut Window) + 'static,
) -> impl IntoElement {
    let is_close = id == "window-close";
    div()
        .id(id)
        .flex()
        .size(px(28.))
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .map(|el| {
            if is_close {
                el.hover(|s| s.bg(theme::color(theme::COL_CLOSE_HOVER)))
                    .active(|s| s.bg(theme::color(theme::COL_CLOSE_ACTIVE)))
            } else {
                el.hover(|s| s.bg(theme::nav_hover()))
                    .active(|s| s.bg(theme::nav_active()))
            }
        })
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            // Keep the press from turning into a title-bar window drag.
            window.prevent_default();
            cx.stop_propagation();
        })
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_click(window);
        })
        .child(
            Icon::new(icon)
                .size(px(14.))
                .text_color(theme::color(theme::COL_WHITE)),
        )
}

/// One of the header's download links, which open a native save dialog
/// exporting the embedded schema files.
fn download_link(name: &'static str) -> impl IntoElement {
    div()
        .id(name)
        .flex()
        .items_center()
        .gap(px(6.))
        .cursor_pointer()
        .on_click(move |_event, window, cx| export_schema(name, window, cx))
        .child(
            svg()
                .path("img/ic_cloud_download_white_24px.svg")
                .size(px(20.))
                .flex_shrink_0(),
        )
        .child(
            div()
                .text_size(px(16.))
                .text_color(theme::color(theme::COL_WHITE))
                .child(name),
        )
}

/// Opens the system save dialog and writes the embedded schema file to
/// the chosen path, replacing the web app's plain downloads.
fn export_schema(name: &'static str, _window: &mut Window, cx: &mut App) {
    let (data, ext): (&'static [u8], &'static str) = match name {
        "schema.json" => (include_bytes!("../../resources/schema.json"), "json"),
        "schema.tl" => (include_bytes!("../../resources/schema.tl"), "tl"),
        _ => return,
    };
    let directory = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let rx = cx.prompt_for_new_path(Path::new(&directory), Some(name));
    cx.spawn(async move |_cx| {
        let Ok(Ok(Some(path))) = rx.await else {
            return; // cancelled or failed, as a cancelled download
        };
        let path = append_extension(path, ext);
        let _ = std::fs::write(path, data);
    })
    .detach();
}

/// Appends the schema file's extension when the chosen path has none,
/// as the Go version's filepath.Ext check did.
fn append_extension(path: PathBuf, ext: &str) -> PathBuf {
    if path.extension().is_some() {
        return path;
    }
    let mut name = path.into_os_string();
    name.push(".");
    name.push(ext);
    PathBuf::from(name)
}
