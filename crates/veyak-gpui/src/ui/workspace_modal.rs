use crate::theme::VeyakTheme;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::*;
use std::rc::Rc;
use veyak_models::Workspace;

pub fn render_workspace_modal(
    theme: &VeyakTheme,
    workspaces: &[Workspace],
    active_workspace_id: Option<&str>,
    input_entity: &Entity<InputState>,
    on_select: Rc<dyn Fn(String, &MouseDownEvent, &mut Window, &mut App)>,
    on_create: Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>,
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
                .w(px(580.0))
                .max_h(px(600.0))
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
                        .py_3p5()
                        .border_b_1()
                        .border_color(theme.border_muted)
                        .bg(theme.panel_raised)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2p5()
                                .child(
                                    div()
                                        .text_size(px(18.0))
                                        .child("📁"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            div()
                                                .text_size(px(14.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(theme.text_primary)
                                                .child("Workspaces"),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.0))
                                                .text_color(theme.text_muted)
                                                .child("Switch between your local API projects and environments"),
                                        ),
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
                                .on_mouse_down(MouseButton::Left, {
                                    let on_close = on_close.clone();
                                    move |e, w, cx| {
                                        on_close(e, w, cx);
                                    }
                                })
                                .child("×"),
                        ),
                )
                // Workspace List Content
                .child(
                    div()
                        .flex_1()
                        .max_h(px(340.0))
                        .overflow_y_scrollbar()
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .children(workspaces.iter().map(|ws| {
                            let is_active = active_workspace_id == Some(&ws.id);
                            let on_select = on_select.clone();
                            let ws_id = ws.id.clone();

                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .p_3()
                                .rounded(px(6.0))
                                .border_1()
                                .border_color(if is_active {
                                    theme.primary
                                } else {
                                    theme.border_muted
                                })
                                .bg(if is_active {
                                    theme.panel_raised
                                } else {
                                    theme.bg
                                })
                                .cursor_pointer()
                                .hover(|s| {
                                    s.bg(theme.panel_raised)
                                        .border_color(theme.border)
                                })
                                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                    on_select(ws_id.clone(), e, w, cx);
                                })
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_3()
                                        .child(
                                            div()
                                                .text_size(px(16.0))
                                                .child(if is_active { "📂" } else { "📁" }),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .child(
                                                    div()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(if is_active {
                                                            theme.text_primary
                                                        } else {
                                                            theme.text_secondary
                                                        })
                                                        .child(ws.name.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(10.0))
                                                        .text_color(theme.text_muted)
                                                        .child(format!("ID: {}", ws.id)),
                                                ),
                                        ),
                                )
                                .child(
                                    if is_active {
                                        div()
                                            .px_2()
                                            .py_0p5()
                                            .rounded(px(4.0))
                                            .bg(rgba(0x22c55e22))
                                            .border_1()
                                            .border_color(rgba(0x22c55e66))
                                            .text_size(px(10.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(0x22c55e))
                                            .child("✓ Active")
                                    } else {
                                        div()
                                            .px_2()
                                            .py_0p5()
                                            .rounded(px(4.0))
                                            .text_size(px(11.0))
                                            .text_color(theme.text_muted)
                                            .child("Click to Switch")
                                    },
                                )
                        })),
                )
                // Footer: Create Workspace Form
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .p_4()
                        .border_t_1()
                        .border_color(theme.border_muted)
                        .bg(theme.panel_raised)
                        .child(
                            div()
                                .flex_1()
                                .child(Input::new(input_entity)),
                        )
                        .child(
                            div()
                                .px_4()
                                .py_1p5()
                                .rounded(px(5.0))
                                .bg(theme.primary)
                                .hover(|s| s.bg(theme.primary_hover))
                                .cursor_pointer()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(0xffffff))
                                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                    on_create(e, w, cx);
                                })
                                .child("+ Create"),
                        ),
                ),
        )
}
