use crate::theme::VeyakTheme;
use gpui_kit::*;

pub fn render_settings_modal(
    theme: &VeyakTheme,
    font_size: f32,
    request_timeout_secs: u64,
    on_close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .absolute()
        .inset_0()
        .bg(rgba(0x00000088))
        .flex()
        .items_center()
        .justify_center()
        // Modal Container
        .child(
            div()
                .w(px(560.0))
                .h(px(460.0))
                .rounded(px(10.0))
                .bg(theme.panel)
                .border_1()
                .border_color(theme.border)
                .shadow_lg()
                .flex()
                .flex_col()
                .overflow_hidden()
                // Modal Header
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px_5()
                        .py_3()
                        .border_b_1()
                        .border_color(theme.border_muted)
                        .bg(theme.panel_raised)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(div().text_size(px(16.0)).child("⚙️"))
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.text_primary)
                                        .child("Preferences & System Settings"),
                                ),
                        )
                        .child(
                            div()
                                .px_2()
                                .py_0p5()
                                .rounded(px(4.0))
                                .cursor_pointer()
                                .text_size(px(14.0))
                                .text_color(theme.text_muted)
                                .hover(|s| s.text_color(theme.text_primary))
                                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                    on_close(e, w, cx);
                                })
                                .child("×"),
                        ),
                )
                // Modal Content
                .child(
                    div()
                        .flex_1()
                        .p_5()
                        .flex()
                        .flex_col()
                        .gap_4()
                        // 1. Rendering Engine
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.text_secondary)
                                        .child("RENDERING & PERFORMANCE"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .p_3()
                                        .rounded(px(6.0))
                                        .bg(theme.bg)
                                        .border_1()
                                        .border_color(theme.border_muted)
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .child(
                                                    div()
                                                        .text_size(px(12.0))
                                                        .text_color(theme.text_primary)
                                                        .child("GPUI Native GPU Accelerated Renderer"),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(10.0))
                                                        .text_color(theme.text_muted)
                                                        .child("Target 120 FPS • Sub-millisecond layout • <25MB RAM"),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .px_2()
                                                .py_1()
                                                .rounded(px(4.0))
                                                .bg(theme.primary)
                                                .text_size(px(10.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(theme.panel)
                                                .child("ACTIVE"),
                                        ),
                                ),
                        )
                        // 2. Typography
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.text_secondary)
                                        .child("TYPOGRAPHY & FONT SIZE"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .p_3()
                                        .rounded(px(6.0))
                                        .bg(theme.bg)
                                        .border_1()
                                        .border_color(theme.border_muted)
                                        .child(
                                            div()
                                                .text_size(px(12.0))
                                                .text_color(theme.text_primary)
                                                .child("Editor Font Size"),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(12.0))
                                                .font_family("monospace")
                                                .text_color(theme.primary)
                                                .child(format!("{:.0}px", font_size)),
                                        ),
                                ),
                        )
                        // 3. Network Timeouts
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.text_secondary)
                                        .child("NETWORK"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .p_3()
                                        .rounded(px(6.0))
                                        .bg(theme.bg)
                                        .border_1()
                                        .border_color(theme.border_muted)
                                        .child(
                                            div()
                                                .text_size(px(12.0))
                                                .text_color(theme.text_primary)
                                                .child("HTTP / gRPC Request Timeout"),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(12.0))
                                                .font_family("monospace")
                                                .text_color(theme.text_secondary)
                                                .child(format!("{} seconds", request_timeout_secs)),
                                        ),
                                ),
                        )
                        // 4. Security & Keyring
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.text_secondary)
                                        .child("SECURITY"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .p_3()
                                        .rounded(px(6.0))
                                        .bg(theme.bg)
                                        .border_1()
                                        .border_color(theme.border_muted)
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .child(
                                                    div()
                                                        .text_size(px(12.0))
                                                        .text_color(theme.text_primary)
                                                        .child("Native OS Keyring (Secret Service / Keychain)"),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(10.0))
                                                        .text_color(theme.text_muted)
                                                        .child("Hardware-backed credential storage"),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .px_2()
                                                .py_1()
                                                .rounded(px(4.0))
                                                .bg(theme.success)
                                                .text_size(px(10.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(theme.bg)
                                                .child("SECURED"),
                                        ),
                                ),
                        ),
                ),
        )
}
