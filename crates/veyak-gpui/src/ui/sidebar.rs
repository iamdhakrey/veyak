use crate::theme::VeyakTheme;
use gpui_kit::*;
use veyak_models::{HttpMethod, RequestItem};

pub fn render_workspace_selector(
    theme: &VeyakTheme,
    workspace_name: &str,
    on_click: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .px_3()
        .py_2()
        .border_b_1()
        .border_color(theme.border_muted)
        .bg(theme.panel)
        .cursor_pointer()
        .hover(|s| s.bg(theme.panel_raised))
        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
            on_click(e, w, cx);
        })
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .overflow_hidden()
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(theme.primary)
                        .child("📁"),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(workspace_name.to_string()),
                ),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(theme.text_muted)
                .child("▾"),
        )
}

pub fn render_sidebar_header(
    theme: &VeyakTheme,
    on_new_collection: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .px_3()
        .py_2()
        .border_b_1()
        .border_color(theme.border_muted)
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(FontWeight::BOLD)
                .text_color(theme.text_muted)
                .child("COLLECTIONS"),
        )
        .child(
            div()
                .px_1p5()
                .py_0p5()
                .rounded(px(4.0))
                .bg(theme.panel_raised)
                .hover(|s| s.bg(theme.border))
                .cursor_pointer()
                .text_size(px(12.0))
                .text_color(theme.text_secondary)
                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                    on_new_collection(e, w, cx);
                })
                .child("+ New"),
        )
}

pub fn render_collection_row(
    theme: &VeyakTheme,
    name: &str,
    on_add_request: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_add_folder: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_delete: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .px_2()
        .py_1()
        .rounded(px(4.0))
        .hover(|s| s.bg(theme.panel_raised))
        // Left: icon & collection name
        .child(
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .overflow_hidden()
                .child(
                    div()
                        .text_size(px(12.0))
                        .child("📦"),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(name.to_string()),
                ),
        )
        // Right: Action buttons
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                // Add Request (+)
                .child(
                    div()
                        .px_1()
                        .py_0p5()
                        .rounded(px(3.0))
                        .hover(|s| s.bg(theme.border))
                        .cursor_pointer()
                        .text_size(px(11.0))
                        .text_color(theme.text_secondary)
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_add_request(e, w, cx);
                        })
                        .child("+"),
                )
                // Add Folder (📁+)
                .child(
                    div()
                        .px_1()
                        .py_0p5()
                        .rounded(px(3.0))
                        .hover(|s| s.bg(theme.border))
                        .cursor_pointer()
                        .text_size(px(10.0))
                        .text_color(theme.text_secondary)
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_add_folder(e, w, cx);
                        })
                        .child("📁+"),
                )
                // Delete Collection (✕)
                .child(
                    div()
                        .px_1()
                        .py_0p5()
                        .rounded(px(3.0))
                        .hover(|s| s.bg(theme.border).text_color(theme.error))
                        .cursor_pointer()
                        .text_size(px(11.0))
                        .text_color(theme.text_muted)
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_delete(e, w, cx);
                        })
                        .child("✕"),
                ),
        )
}

pub fn render_folder_row(
    theme: &VeyakTheme,
    name: &str,
    indent: f32,
    on_add_request: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_delete: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .pl(px(indent))
        .pr_2()
        .py_1()
        .rounded(px(4.0))
        .hover(|s| s.bg(theme.panel_raised))
        // Left: icon & folder name
        .child(
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .overflow_hidden()
                .child(
                    div()
                        .text_size(px(12.0))
                        .child("📁"),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_secondary)
                        .child(name.to_string()),
                ),
        )
        // Right: Action buttons
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                // Add Request inside folder (+)
                .child(
                    div()
                        .px_1()
                        .py_0p5()
                        .rounded(px(3.0))
                        .hover(|s| s.bg(theme.border))
                        .cursor_pointer()
                        .text_size(px(11.0))
                        .text_color(theme.text_secondary)
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_add_request(e, w, cx);
                        })
                        .child("+"),
                )
                // Delete Folder (✕)
                .child(
                    div()
                        .px_1()
                        .py_0p5()
                        .rounded(px(3.0))
                        .hover(|s| s.bg(theme.border).text_color(theme.error))
                        .cursor_pointer()
                        .text_size(px(11.0))
                        .text_color(theme.text_muted)
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_delete(e, w, cx);
                        })
                        .child("✕"),
                ),
        )
}

pub fn render_request_row(
    theme: &VeyakTheme,
    request: &RequestItem,
    is_active: bool,
    indent: f32,
    on_click: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_duplicate: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_delete: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let (method_str, name) = match request {
        RequestItem::Http(r) => {
            let m = if matches!(r.method, HttpMethod::Ws) { "WS" } else { r.method.as_str() };
            (m, r.name.as_str())
        }
        RequestItem::Grpc(r) => ("GRPC", r.name.as_str()),
        RequestItem::GraphQL(r) => ("GQL", r.name.as_str()),
    };

    let method_color = theme.method_color(method_str);

    div()
        .flex()
        .items_center()
        .justify_between()
        .pl(px(indent))
        .pr_2()
        .py_1()
        .rounded(px(4.0))
        .bg(if is_active {
            theme.panel_raised
        } else {
            theme.transparent
        })
        .hover(|s| s.bg(theme.panel_raised))
        // Left: Method badge and Request Name
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .flex_1()
                .overflow_hidden()
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                    on_click(e, w, cx);
                })
                .child(
                    div()
                        .px_1()
                        .py_0p5()
                        .rounded(px(3.0))
                        .text_size(px(9.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(method_color)
                        .child(method_str.to_uppercase()),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.0))
                        .text_color(if is_active {
                            theme.text_primary
                        } else {
                            theme.text_secondary
                        })
                        .child(name.to_string()),
                ),
        )
        // Right: Request actions
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                // Duplicate Request (⎘)
                .child(
                    div()
                        .px_1()
                        .py_0p5()
                        .rounded(px(3.0))
                        .hover(|s| s.bg(theme.border))
                        .cursor_pointer()
                        .text_size(px(11.0))
                        .text_color(theme.text_secondary)
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_duplicate(e, w, cx);
                        })
                        .child("⎘"),
                )
                // Delete Request (✕)
                .child(
                    div()
                        .px_1()
                        .py_0p5()
                        .rounded(px(3.0))
                        .hover(|s| s.bg(theme.border).text_color(theme.error))
                        .cursor_pointer()
                        .text_size(px(11.0))
                        .text_color(theme.text_muted)
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_delete(e, w, cx);
                        })
                        .child("✕"),
                ),
        )
}
