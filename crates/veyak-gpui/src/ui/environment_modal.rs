use crate::theme::VeyakTheme;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::*;
use std::rc::Rc;
use veyak_models::{Environment, EnvironmentVariable};

pub fn render_environment_modal(
    theme: &VeyakTheme,
    environments: &[Environment],
    active_env_id: Option<&str>,
    variables: &[EnvironmentVariable],
    on_select_env: Rc<dyn Fn(String, &MouseDownEvent, &mut Window, &mut App)>,
    on_add_env: Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>,
    on_add_var: Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>,
    on_toggle_var: Rc<dyn Fn(usize, &MouseDownEvent, &mut Window, &mut App)>,
    on_delete_var: Rc<dyn Fn(usize, &MouseDownEvent, &mut Window, &mut App)>,
    on_close: Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>,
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
                .w(px(720.0))
                .h(px(520.0))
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
                                .child(
                                    div()
                                        .text_size(px(16.0))
                                        .child("🌐"),
                                )
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.text_primary)
                                        .child("Environments & Secret Variables"),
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
                // Modal Body (Split: Environment List (left) + Variables Table (right))
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .overflow_hidden()
                        // Environments List
                        .child(
                            div()
                                .w(px(200.0))
                                .border_r_1()
                                .border_color(theme.border_muted)
                                .bg(theme.bg)
                                .flex()
                                .flex_col()
                                // Header
                                .child(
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
                                                .child("ENVIRONMENTS"),
                                        )
                                        .child(
                                            div()
                                                .px_1p5()
                                                .py_0p5()
                                                .rounded(px(3.0))
                                                .bg(theme.panel_raised)
                                                .cursor_pointer()
                                                .text_size(px(11.0))
                                                .text_color(theme.text_secondary)
                                                .hover(|s| s.text_color(theme.text_primary))
                                                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                                    on_add_env(e, w, cx);
                                                })
                                                .child("+ Add"),
                                        ),
                                )
                                // Environment items
                                .child(
                                    div()
                                        .flex_1()
                                        .overflow_y_scrollbar()
                                        .p_1()
                                        .children(environments.iter().map(|env| {
                                            let is_selected =
                                                active_env_id == Some(env.id.as_str());
                                            let env_id = env.id.clone();
                                            let cb = on_select_env.clone();

                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .px_3()
                                                .py_2()
                                                .rounded(px(6.0))
                                                .cursor_pointer()
                                                .bg(if is_selected {
                                                    theme.panel_raised
                                                } else {
                                                    theme.transparent
                                                })
                                                .text_size(px(12.0))
                                                .text_color(if is_selected {
                                                    theme.text_primary
                                                } else {
                                                    theme.text_secondary
                                                })
                                                .hover(|s| s.bg(theme.panel_raised))
                                                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                                    cb(env_id.clone(), e, w, cx);
                                                })
                                                .child("🌍")
                                                .child(env.name.clone())
                                        })),
                                ),
                        )
                        // Variables Table
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .overflow_hidden()
                                // Header
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .px_4()
                                        .py_2()
                                        .border_b_1()
                                        .border_color(theme.border_muted)
                                        .child(
                                            div()
                                                .text_size(px(11.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(theme.text_muted)
                                                .child("KEY / SECRET VALUE"),
                                        )
                                        .child(
                                            div()
                                                .px_2p5()
                                                .py_1()
                                                .rounded(px(4.0))
                                                .bg(theme.primary)
                                                .hover(|s| s.bg(theme.primary_hover))
                                                .cursor_pointer()
                                                .text_size(px(11.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(theme.panel)
                                                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                                    on_add_var(e, w, cx);
                                                })
                                                .child("+ Add Variable"),
                                        ),
                                )
                                // Variables Rows
                                .child(
                                    div()
                                        .flex_1()
                                        .overflow_y_scrollbar()
                                        .children(variables.iter().enumerate().map(|(idx, var)| {
                                            let toggle_cb = on_toggle_var.clone();
                                            let delete_cb = on_delete_var.clone();
                                            let is_enabled = var.enabled;
                                            let is_secret = var.is_secret;

                                            div()
                                                .flex()
                                                .items_center()
                                                .h(px(34.0))
                                                .px_4()
                                                .border_b_1()
                                                .border_color(theme.border_muted)
                                                .text_size(px(12.0))
                                                .hover(|s| s.bg(theme.panel_raised))
                                                // Checkbox
                                                .child(
                                                    div()
                                                        .w(px(24.0))
                                                        .cursor_pointer()
                                                        .text_color(if is_enabled {
                                                            theme.primary
                                                        } else {
                                                            theme.text_muted
                                                        })
                                                        .child(if is_enabled { "☑" } else { "☐" })
                                                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                                            toggle_cb(idx, e, w, cx);
                                                        }),
                                                )
                                                // Variable Key
                                                .child(
                                                    div()
                                                        .w(px(180.0))
                                                        .font_family("monospace")
                                                        .text_color(theme.text_primary)
                                                        .child(var.key.clone()),
                                                )
                                                // Value
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .font_family("monospace")
                                                        .text_color(theme.text_secondary)
                                                        .child(if is_secret {
                                                            "•••••••• (Encrypted Keyring)".to_string()
                                                        } else {
                                                            var.value.clone()
                                                        }),
                                                )
                                                // Secret Badge
                                                .child(
                                                    div()
                                                        .px_1p5()
                                                        .py_0p5()
                                                        .rounded(px(3.0))
                                                        .bg(if is_secret {
                                                            theme.primary
                                                        } else {
                                                            theme.panel_raised
                                                        })
                                                        .text_size(px(9.0))
                                                        .text_color(if is_secret {
                                                            theme.panel
                                                        } else {
                                                            theme.text_muted
                                                        })
                                                        .child(if is_secret { "🔒 KEYRING" } else { "PLAIN" }),
                                                )
                                                // Delete
                                                .child(
                                                    div()
                                                        .w(px(28.0))
                                                        .flex()
                                                        .justify_end()
                                                        .cursor_pointer()
                                                        .text_color(theme.text_muted)
                                                        .hover(|s| s.text_color(theme.error))
                                                        .child("×")
                                                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                                            delete_cb(idx, e, w, cx);
                                                        }),
                                                )
                                        })),
                                ),
                        ),
                ),
        )
}
