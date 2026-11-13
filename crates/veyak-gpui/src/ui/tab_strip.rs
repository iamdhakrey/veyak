use crate::state::tabs::RequestTab;
use crate::theme::VeyakTheme;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

pub fn render_tab(
    theme: &VeyakTheme,
    tab: &RequestTab,
    is_active: bool,
    on_select: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let method_label = tab.method_label();
    let method_color = theme.method_color(&method_label);

    div()
        .flex()
        .items_center()
        .gap_2()
        .h(px(34.0))
        .px_3()
        .border_r_1()
        .border_color(theme.border_muted)
        .bg(if is_active {
            theme.bg
        } else {
            theme.panel
        })
        .border_b_2()
        .border_color(if is_active {
            theme.primary
        } else {
            theme.transparent
        })
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
            on_select(e, w, cx);
        })
        // Method badge
        .child(
            div()
                .text_size(px(10.0))
                .font_weight(FontWeight::BOLD)
                .text_color(method_color)
                .child(method_label),
        )
        // Tab title
        .child(
            div()
                .max_w(px(140.0))
                .truncate()
                .text_size(px(12.0))
                .text_color(if is_active {
                    theme.text_primary
                } else {
                    theme.text_secondary
                })
                .child(tab.name().to_string()),
        )
        // Dirty indicator
        .when(tab.is_dirty, |d| {
            d.child(
                div()
                    .w(px(6.0))
                    .h(px(6.0))
                    .rounded_full()
                    .bg(theme.warning),
            )
        })
        // Close button
        .child(
            div()
                .px_1()
                .rounded(px(3.0))
                .text_size(px(12.0))
                .text_color(theme.text_muted)
                .hover(|s| s.bg(theme.panel_raised).text_color(theme.text_primary))
                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                    on_close(e, w, cx);
                })
                .child("×"),
        )
}

pub fn render_tab_strip_header(
    theme: &VeyakTheme,
    on_new_tab: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .px_2()
        .h(px(34.0))
        .child(
            div()
                .px_2()
                .py_1()
                .rounded(px(4.0))
                .text_size(px(14.0))
                .text_color(theme.text_muted)
                .hover(|s| s.bg(theme.panel_raised).text_color(theme.text_primary))
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                    on_new_tab(e, w, cx);
                })
                .child("+"),
        )
}
