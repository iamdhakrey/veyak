use crate::theme::VeyakTheme;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

pub fn render_titlebar(
    theme: &VeyakTheme,
    workspace_name: String,
    environment_name: Option<String>,
    is_maximized: bool,
    on_toggle_sidebar: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_toggle_workspace_modal: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_toggle_cmd_palette: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_toggle_code_modal: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_toggle_import_modal: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_toggle_env_modal: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_toggle_settings_modal: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let is_macos = cfg!(target_os = "macos");

    div()
        .id("titlebar")
        .flex()
        .items_center()
        .justify_between()
        .h(px(40.0))
        .px_4()
        .when(is_macos, |s| s.pl(px(76.0)))
        .bg(theme.panel)
        .border_b_1()
        .border_color(theme.border)
        .window_control_area(WindowControlArea::Drag)
        .on_click(|event, window, _| {
            if event.click_count() == 2 {
                window.zoom_window();
            }
        })
        // Left: Sidebar Toggle, Logo & Workspace Pill
        .child(
            div()
                .flex()
                .items_center()
                .gap_2p5()
                // Sidebar Toggle Button
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(26.0))
                        .h(px(26.0))
                        .rounded(px(4.0))
                        .bg(theme.panel_raised)
                        .border_1()
                        .border_color(theme.border_muted)
                        .cursor_pointer()
                        .text_size(px(12.0))
                        .text_color(theme.text_secondary)
                        .hover(|s| s.bg(theme.border).text_color(theme.text_primary))
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_toggle_sidebar(e, w, cx);
                        })
                        .child("⊞"),
                )
                // App Logo
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .child(
                            div()
                                .text_color(theme.primary)
                                .font_weight(FontWeight::BOLD)
                                .child("⚡"),
                        )
                        .child(
                            div()
                                .text_color(theme.text_primary)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(13.0))
                                .child("Veyak"),
                        ),
                )
                .child(
                    div()
                        .w(px(1.0))
                        .h(px(14.0))
                        .bg(theme.border),
                )
                // Workspace Pill (Clickable)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .px_2()
                        .py_0p5()
                        .rounded(px(4.0))
                        .bg(theme.panel_raised)
                        .cursor_pointer()
                        .hover(|s| s.bg(theme.border).text_color(theme.text_primary))
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_toggle_workspace_modal(e, w, cx);
                        })
                        .text_color(theme.text_secondary)
                        .text_size(px(12.0))
                        .child(format!("📁 {} ▾", workspace_name)),
                ),
        )
        // Center: Command Palette Pill (Quick Search ⌘K)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .px_3()
                .py_1()
                .rounded(px(6.0))
                .bg(theme.bg)
                .border_1()
                .border_color(theme.border_muted)
                .cursor_pointer()
                .hover(|s| s.border_color(theme.border))
                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                    on_toggle_cmd_palette(e, w, cx);
                })
                .child(
                    div()
                        .text_color(theme.text_muted)
                        .text_size(px(12.0))
                        .child("Search requests, collections..."),
                )
                .child(
                    div()
                        .px_1p5()
                        .py_0p5()
                        .rounded(px(3.0))
                        .bg(theme.panel_raised)
                        .text_color(theme.text_secondary)
                        .text_size(px(10.0))
                        .font_weight(FontWeight::MEDIUM)
                        .child("⌘K"),
                ),
        )
        // Right: Code Gen, Import/Export, Environment & Settings Actions
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                // Code Snippets Button
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .px_2p5()
                        .py_1()
                        .rounded(px(4.0))
                        .bg(theme.panel_raised)
                        .border_1()
                        .border_color(theme.border_muted)
                        .cursor_pointer()
                        .text_size(px(11.0))
                        .text_color(theme.text_secondary)
                        .hover(|s| s.bg(theme.border).text_color(theme.text_primary))
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_toggle_code_modal(e, w, cx);
                        })
                        .child("{ </ > } Code"),
                )
                // Import / Export Button
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .px_2p5()
                        .py_1()
                        .rounded(px(4.0))
                        .bg(theme.panel_raised)
                        .border_1()
                        .border_color(theme.border_muted)
                        .cursor_pointer()
                        .text_size(px(11.0))
                        .text_color(theme.text_secondary)
                        .hover(|s| s.bg(theme.border).text_color(theme.text_primary))
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_toggle_import_modal(e, w, cx);
                        })
                        .child("⇄ Import/Export"),
                )
                // Environment Pill (Click to open Environment modal)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .px_2()
                        .py_1()
                        .rounded(px(4.0))
                        .bg(theme.panel_raised)
                        .border_1()
                        .border_color(theme.border_muted)
                        .cursor_pointer()
                        .hover(|s| s.bg(theme.border))
                        .text_size(px(12.0))
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_toggle_env_modal(e, w, cx);
                        })
                        .child(
                            div()
                                .w(px(6.0))
                                .h(px(6.0))
                                .rounded_full()
                                .bg(if environment_name.is_some() {
                                    theme.success
                                } else {
                                    theme.text_muted
                                }),
                        )
                        .child(
                            div()
                                .text_color(theme.text_secondary)
                                .child(environment_name.unwrap_or_else(|| "No Environment".into())),
                        ),
                )
                // Settings Button (Click to open Settings modal)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(28.0))
                        .h(px(28.0))
                        .rounded(px(4.0))
                        .bg(theme.panel_raised)
                        .border_1()
                        .border_color(theme.border_muted)
                        .cursor_pointer()
                        .hover(|s| s.bg(theme.border))
                        .text_size(px(12.0))
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_toggle_settings_modal(e, w, cx);
                        })
                        .child("⚙️"),
                )
                // Window Controls Divider & Buttons (Minimize, Maximize / Restore, Close)
                .when(!is_macos, |d| {
                    d.child(
                        div()
                            .w(px(1.0))
                            .h(px(16.0))
                            .bg(theme.border_muted)
                            .mx_1(),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            // Minimize Button
                            .child(
                                div()
                                    .id("window-minimize-btn")
                                    .window_control_area(WindowControlArea::Min)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(28.0))
                                    .h(px(28.0))
                                    .rounded(px(4.0))
                                    .bg(theme.panel_raised)
                                    .border_1()
                                    .border_color(theme.border_muted)
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.border).text_color(theme.text_primary))
                                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                                        window.prevent_default();
                                        cx.stop_propagation();
                                        window.minimize_window();
                                    })
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.text_secondary)
                                            .child("—"),
                                    ),
                            )
                            // Maximize / Restore Button
                            .child(
                                div()
                                    .id("window-maximize-btn")
                                    .window_control_area(WindowControlArea::Max)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(28.0))
                                    .h(px(28.0))
                                    .rounded(px(4.0))
                                    .bg(theme.panel_raised)
                                    .border_1()
                                    .border_color(theme.border_muted)
                                    .cursor_pointer()
                                    .hover(|s| s.bg(theme.border).text_color(theme.text_primary))
                                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                                        window.prevent_default();
                                        cx.stop_propagation();
                                        window.zoom_window();
                                    })
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.text_secondary)
                                            .child(if is_maximized { "❐" } else { "□" }),
                                    ),
                            )
                            // Close Button
                            .child(
                                div()
                                    .id("window-close-btn")
                                    .window_control_area(WindowControlArea::Close)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(28.0))
                                    .h(px(28.0))
                                    .rounded(px(4.0))
                                    .bg(theme.panel_raised)
                                    .border_1()
                                    .border_color(theme.border_muted)
                                    .cursor_pointer()
                                    .hover(|s| {
                                        s.bg(rgb(0xe81123))
                                            .text_color(rgb(0xffffff))
                                            .border_color(rgb(0xe81123))
                                    })
                                    .active(|s| {
                                        s.bg(rgb(0xb80010))
                                            .text_color(rgb(0xffffff))
                                            .border_color(rgb(0xb80010))
                                    })
                                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                                        window.prevent_default();
                                        cx.stop_propagation();
                                        window.remove_window();
                                    })
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.text_secondary)
                                            .child("✕"),
                                    ),
                            ),
                    )
                }),
        )
}
