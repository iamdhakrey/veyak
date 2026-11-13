use crate::state::tabs::RequestTab;
use crate::theme::VeyakTheme;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

pub fn render_address_bar(
    theme: &VeyakTheme,
    tab: &RequestTab,
    url_input: &Entity<InputState>,
    is_ws_connected: bool,
    on_send: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_save: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let method_label = tab.method_label();
    let method_color = theme.method_color(&method_label);
    let url = tab.url();
    let has_env_vars = url.contains("{{") && url.contains("}}");
    let is_ws = tab.is_ws();

    div()
        .flex()
        .items_center()
        .gap_2()
        .p_3()
        .border_b_1()
        .border_color(theme.border_muted)
        .bg(theme.panel)
        // URL Bar Box
        .child(
            div()
                .flex()
                .flex_1()
                .items_center()
                .h(px(36.0))
                .px_2()
                .rounded(px(6.0))
                .bg(theme.bg)
                .border_1()
                .border_color(theme.border)
                // Method Badge
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .rounded(px(4.0))
                        .bg(theme.panel_raised)
                        .text_size(px(11.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(method_color)
                        .child(method_label),
                )
                .child(
                    div()
                        .w(px(1.0))
                        .h(px(16.0))
                        .mx_2()
                        .bg(theme.border_muted),
                )
                // URL Input Field
                .child(
                    div()
                        .flex_1()
                        .child(
                            Input::new(url_input)
                                .appearance(false)
                                .bordered(false),
                        ),
                )
                // Env var tag indicator
                .when(has_env_vars, |d| {
                    d.child(
                        div()
                            .px_1p5()
                            .py_0p5()
                            .rounded(px(3.0))
                            .bg(theme.panel_raised)
                            .text_size(px(10.0))
                            .text_color(theme.primary)
                            .child("{{env}}"),
                    )
                }),
        )
        // Action Button: Connect/Disconnect for WS, Send for HTTP/others
        .child(if is_ws {
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(36.0))
                .px_5()
                .rounded(px(6.0))
                .bg(if is_ws_connected {
                    theme.error
                } else {
                    theme.primary
                })
                .hover(|s| s.opacity(0.9))
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                    on_send(e, w, cx);
                })
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(0xffffff))
                        .child(if is_ws_connected {
                            "Disconnect"
                        } else {
                            "Connect"
                        }),
                )
        } else {
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(36.0))
                .px_5()
                .rounded(px(6.0))
                .bg(if tab.is_sending {
                    theme.panel_raised
                } else {
                    theme.primary
                })
                .hover(|s| s.bg(theme.primary_hover))
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                    on_send(e, w, cx);
                })
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(0xffffff))
                        .child(if tab.is_sending {
                            "Sending..."
                        } else {
                            "Send"
                        }),
                )
        })
        // Save Button
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(36.0))
                .px_3()
                .rounded(px(6.0))
                .bg(theme.panel_raised)
                .hover(|s| s.bg(theme.border))
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                    on_save(e, w, cx);
                })
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(if tab.is_dirty {
                            theme.warning
                        } else {
                            theme.text_secondary
                        })
                        .child("💾 Save"),
                ),
        )
}
