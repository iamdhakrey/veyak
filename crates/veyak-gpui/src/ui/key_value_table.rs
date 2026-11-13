use crate::theme::VeyakTheme;
use gpui_kit::*;
use veyak_models::KeyValueRow;

pub fn render_key_value_table(
    theme: &VeyakTheme,
    title: &str,
    rows: &[KeyValueRow],
    on_toggle: impl Fn(usize, &MouseDownEvent, &mut Window, &mut App) + 'static + Clone,
    on_delete: impl Fn(usize, &MouseDownEvent, &mut Window, &mut App) + 'static + Clone,
    on_add_row: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .size_full()
        .child(
            // Header Row
            div()
                .flex()
                .items_center()
                .h(px(30.0))
                .px_3()
                .bg(theme.panel_raised)
                .border_b_1()
                .border_color(theme.border_muted)
                .text_size(px(11.0))
                .font_weight(FontWeight::BOLD)
                .text_color(theme.text_muted)
                .child(div().w(px(28.0)).child(""))
                .child(div().flex_1().child("KEY"))
                .child(div().flex_1().child("VALUE"))
                .child(div().w(px(28.0)).child("")),
        )
        // Rows
        .child(
            div()
                .flex()
                .flex_col()
                .children(rows.iter().enumerate().map(|(idx, row)| {
                    let toggle_cb = on_toggle.clone();
                    let delete_cb = on_delete.clone();
                    let is_enabled = row.enabled;

                    div()
                        .flex()
                        .items_center()
                        .h(px(32.0))
                        .px_3()
                        .border_b_1()
                        .border_color(theme.border_muted)
                        .text_size(px(12.0))
                        .hover(|s| s.bg(theme.panel_raised))
                        // Enabled checkbox
                        .child(
                            div()
                                .w(px(28.0))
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
                        // Key
                        .child(
                            div()
                                .flex_1()
                                .text_color(if is_enabled {
                                    theme.text_primary
                                } else {
                                    theme.text_muted
                                })
                                .child(if row.key.is_empty() {
                                    "(empty key)".to_string()
                                } else {
                                    row.key.clone()
                                }),
                        )
                        // Value
                        .child(
                            div()
                                .flex_1()
                                .text_color(if is_enabled {
                                    theme.text_secondary
                                } else {
                                    theme.text_muted
                                })
                                .child(if row.value.is_empty() {
                                    "(empty value)".to_string()
                                } else {
                                    row.value.clone()
                                }),
                        )
                        // Delete Button (×)
                        .child(
                            div()
                                .w(px(28.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .text_color(theme.text_muted)
                                .hover(|s| s.text_color(theme.error))
                                .child("×")
                                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                    delete_cb(idx, e, w, cx);
                                }),
                        )
                })),
        )
        // Add Row Button
        .child(
            div()
                .flex()
                .items_center()
                .p_3()
                .child(
                    div()
                        .px_3()
                        .py_1()
                        .rounded(px(4.0))
                        .bg(theme.panel_raised)
                        .hover(|s| s.bg(theme.border))
                        .cursor_pointer()
                        .text_size(px(12.0))
                        .text_color(theme.text_secondary)
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_add_row(e, w, cx);
                        })
                        .child(format!("+ Add {}", title)),
                ),
        )
}
