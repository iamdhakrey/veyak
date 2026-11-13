use crate::theme::VeyakTheme;
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WsFrameDirection {
    Incoming,
    Outgoing,
}

#[derive(Debug, Clone)]
pub struct WsFrameItem {
    pub id: String,
    pub direction: WsFrameDirection,
    pub timestamp: String,
    pub payload: String,
}

pub fn render_ws_panel(
    theme: &VeyakTheme,
    is_connected: bool,
    frames: &[WsFrameItem],
    message_input: &Entity<TextareaState>,
    on_toggle_connect: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_send_message: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .size_full()
        .bg(theme.panel)
        // Top Connection Bar
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px_4()
                .py_2()
                .border_b_1()
                .border_color(theme.border_muted)
                .bg(theme.panel_raised)
                // Connection Status
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .w(px(8.0))
                                .h(px(8.0))
                                .rounded(px(4.0))
                                .bg(if is_connected {
                                    theme.success
                                } else {
                                    theme.text_muted
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme.text_primary)
                                .child(if is_connected {
                                    "Connected to WebSocket"
                                } else {
                                    "Disconnected"
                                }),
                        ),
                )
                // Connect/Disconnect Button
                .child(
                    div()
                        .px_3()
                        .py_1()
                        .rounded(px(4.0))
                        .bg(if is_connected {
                            theme.error
                        } else {
                            theme.primary
                        })
                        .hover(|s| s.opacity(0.9))
                        .cursor_pointer()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.panel)
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_toggle_connect(e, w, cx);
                        })
                        .child(if is_connected {
                            "Disconnect"
                        } else {
                            "Connect"
                        }),
                ),
        )
        // Split: Message Timeline (top flex-1) + Send Composer (bottom)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .overflow_hidden()
                // Timeline List
                .child(
                    div()
                        .flex_1()
                        .overflow_y_scrollbar()
                        .p_3()
                        .gap_2()
                        .flex()
                        .flex_col()
                        .children(if frames.is_empty() {
                            vec![div()
                                .flex()
                                .size_full()
                                .items_center()
                                .justify_center()
                                .text_size(px(12.0))
                                .text_color(theme.text_muted)
                                .child("No WebSocket messages yet. Connect to stream frames.")
                                .into_any_element()]
                        } else {
                            frames
                                .iter()
                                .map(|f| {
                                    let is_in = f.direction == WsFrameDirection::Incoming;
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .p_2p5()
                                        .rounded(px(6.0))
                                        .bg(theme.bg)
                                        .border_1()
                                        .border_color(theme.border_muted)
                                        // Header
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .justify_between()
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap_1p5()
                                                        .child(
                                                            div()
                                                                .px_1p5()
                                                                .py_0p5()
                                                                .rounded(px(3.0))
                                                                .bg(if is_in {
                                                                    theme.primary
                                                                } else {
                                                                    theme.panel_raised
                                                                })
                                                                .text_size(px(10.0))
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(theme.panel)
                                                                .child(if is_in { "▼ RECV" } else { "▲ SENT" }),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_size(px(11.0))
                                                                .text_color(theme.text_muted)
                                                                .child(f.timestamp.clone()),
                                                        ),
                                                ),
                                        )
                                        // Payload
                                        .child(
                                            div()
                                                .font_family("monospace")
                                                .text_size(px(12.0))
                                                .text_color(theme.text_primary)
                                                .child(f.payload.clone()),
                                        )
                                        .into_any_element()
                                })
                                .collect()
                        }),
                )
                // Message Composer
                .child(
                    div()
                        .h(px(120.0))
                        .border_t_1()
                        .border_color(theme.border_muted)
                        .bg(theme.panel_raised)
                        .p_2()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .bg(theme.bg)
                                .rounded(px(4.0))
                                .border_1()
                                .border_color(theme.border_muted)
                                .child(Textarea::new(message_input)),
                        )
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .child(
                                    div()
                                        .px_4()
                                        .py_1()
                                        .rounded(px(4.0))
                                        .bg(theme.primary)
                                        .hover(|s| s.bg(theme.primary_hover))
                                        .cursor_pointer()
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.panel)
                                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                            on_send_message(e, w, cx);
                                        })
                                        .child("Send Frame 📤"),
                                ),
                        ),
                ),
        )
}
