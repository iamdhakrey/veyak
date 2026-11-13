use crate::theme::VeyakTheme;
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportExportTab {
    Import,
    Export,
}

pub fn render_import_export_modal(
    theme: &VeyakTheme,
    active_tab: ImportExportTab,
    import_input: &Entity<TextareaState>,
    export_preview_input: &Entity<TextareaState>,
    detected_format: Option<&str>,
    on_select_tab: Rc<dyn Fn(ImportExportTab, &MouseDownEvent, &mut Window, &mut App)>,
    on_execute_import: Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>,
    on_copy_export: Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>,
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
                .w(px(740.0))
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
                                .child(div().text_size(px(16.0)).child("⇄"))
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.text_primary)
                                        .child("Import & Export Studio"),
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
                                    let close_cb = on_close.clone();
                                    move |e, w, cx| close_cb(e, w, cx)
                                })
                                .child("×"),
                        ),
                )
                // Tab Switcher (Import vs Export)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .px_3()
                        .h(px(36.0))
                        .border_b_1()
                        .border_color(theme.border_muted)
                        .bg(theme.bg)
                        .child({
                            let is_import = active_tab == ImportExportTab::Import;
                            let cb = on_select_tab.clone();
                            div()
                                .px_3()
                                .py_1()
                                .rounded(px(4.0))
                                .text_size(px(12.0))
                                .cursor_pointer()
                                .bg(if is_import {
                                    theme.panel_raised
                                } else {
                                    theme.transparent
                                })
                                .text_color(if is_import {
                                    theme.text_primary
                                } else {
                                    theme.text_secondary
                                })
                                .hover(|s| s.text_color(theme.text_primary))
                                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                    cb(ImportExportTab::Import, e, w, cx);
                                })
                                .child("📥 Import (cURL / Postman / OpenAPI)")
                        })
                        .child({
                            let is_export = active_tab == ImportExportTab::Export;
                            let cb = on_select_tab.clone();
                            div()
                                .px_3()
                                .py_1()
                                .rounded(px(4.0))
                                .text_size(px(12.0))
                                .cursor_pointer()
                                .bg(if is_export {
                                    theme.panel_raised
                                } else {
                                    theme.transparent
                                })
                                .text_color(if is_export {
                                    theme.text_primary
                                } else {
                                    theme.text_secondary
                                })
                                .hover(|s| s.text_color(theme.text_primary))
                                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                    cb(ImportExportTab::Export, e, w, cx);
                                })
                                .child("📤 Export Collections & Workspaces")
                        }),
                )
                // Tab Content
                .child(match active_tab {
                    ImportExportTab::Import => div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .p_4()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(theme.text_secondary)
                                        .child("Paste raw cURL, Postman Collection v2.1 JSON, or OpenAPI 3.0/3.1 YAML/JSON:"),
                                )
                                .when(detected_format.is_some(), |d| {
                                    d.child(
                                        div()
                                            .px_2()
                                            .py_0p5()
                                            .rounded(px(3.0))
                                            .bg(theme.primary)
                                            .text_size(px(10.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.panel)
                                            .child(format!("Format: {}", detected_format.unwrap())),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .flex_1()
                                .p_2()
                                .rounded(px(6.0))
                                .bg(theme.bg)
                                .border_1()
                                .border_color(theme.border_muted)
                                .font_family("monospace")
                                .text_size(px(12.0))
                                .child(Textarea::new(import_input)),
                        )
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .child(
                                    div()
                                        .px_4()
                                        .py_1p5()
                                        .rounded(px(5.0))
                                        .bg(theme.primary)
                                        .hover(|s| s.bg(theme.primary_hover))
                                        .cursor_pointer()
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.panel)
                                        .on_mouse_down(MouseButton::Left, {
                                            let import_cb = on_execute_import.clone();
                                            move |e, w, cx| import_cb(e, w, cx)
                                        })
                                        .child("Import into Workspace 📥"),
                                ),
                        )
                        .into_any_element(),
                    ImportExportTab::Export => div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .p_4()
                        .gap_3()
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(theme.text_secondary)
                                .child("Export JSON representation (Postman v2.1 / Veyak compatible):"),
                        )
                        .child(
                            div()
                                .flex_1()
                                .p_2()
                                .rounded(px(6.0))
                                .bg(theme.bg)
                                .border_1()
                                .border_color(theme.border_muted)
                                .font_family("monospace")
                                .text_size(px(12.0))
                                .child(Textarea::new(export_preview_input)),
                        )
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .child(
                                    div()
                                        .px_4()
                                        .py_1p5()
                                        .rounded(px(5.0))
                                        .bg(theme.primary)
                                        .hover(|s| s.bg(theme.primary_hover))
                                        .cursor_pointer()
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.panel)
                                        .on_mouse_down(MouseButton::Left, {
                                            let copy_cb = on_copy_export.clone();
                                            move |e, w, cx| copy_cb(e, w, cx)
                                        })
                                        .child("Copy Export JSON 📋"),
                                ),
                        )
                        .into_any_element(),
                }),
        )
}
