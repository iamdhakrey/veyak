use crate::theme::VeyakTheme;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::*;
use veyak_models::{HttpMethod, RequestItem};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteAction {
    SendRequest,
    SaveRequest,
    CloseTab,
    NewRequest,
    ToggleSidebar,
    OpenEnvironments,
    OpenSettings,
    OpenCodeSnippet,
    OpenImportExport,
}

pub fn render_command_palette(
    theme: &VeyakTheme,
    search_input: &Entity<InputState>,
    query: &str,
    requests: &[RequestItem],
    on_select_action: impl Fn(PaletteAction, &mut Window, &mut App) + 'static + Clone,
    on_select_request: impl Fn(RequestItem, &mut Window, &mut App) + 'static + Clone,
    on_close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let q = query.trim().to_lowercase();

    let all_actions = [
        (PaletteAction::SendRequest, "⚡ Send Active Request", "Ctrl+Enter"),
        (PaletteAction::SaveRequest, "💾 Save Active Request", "Ctrl+S"),
        (PaletteAction::NewRequest, "➕ New HTTP Request", "Ctrl+T"),
        (PaletteAction::CloseTab, "✕ Close Current Tab", "Ctrl+W"),
        (PaletteAction::ToggleSidebar, "📁 Toggle Sidebar", "Ctrl+B"),
        (PaletteAction::OpenEnvironments, "🌐 Manage Environments & Variables", ""),
        (PaletteAction::OpenSettings, "⚙ Application Settings", ""),
        (PaletteAction::OpenCodeSnippet, "💻 Code Snippet Generator", "Ctrl+Shift+C"),
        (PaletteAction::OpenImportExport, "📥 Import / Export Data", "Ctrl+I"),
    ];

    let matching_actions: Vec<_> = all_actions
        .iter()
        .filter(|(_, title, shortcut)| {
            if q.is_empty() {
                true
            } else {
                title.to_lowercase().contains(&q) || shortcut.to_lowercase().contains(&q)
            }
        })
        .collect();

    let matching_requests: Vec<_> = requests
        .iter()
        .filter(|req| {
            if q.is_empty() {
                true
            } else {
                let name = req.name().to_lowercase();
                let url = req.url().to_lowercase();
                name.contains(&q) || url.contains(&q)
            }
        })
        .cloned()
        .collect();

    div()
        .absolute()
        .inset_0()
        .flex()
        .items_start()
        .justify_center()
        .pt(px(80.0))
        .bg(gpui_kit::rgba(0x000000aa))
        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
            on_close(e, w, cx);
        })
        .child(
            div()
                .w(px(580.0))
                .max_h(px(460.0))
                .flex()
                .flex_col()
                .rounded(px(10.0))
                .bg(theme.panel)
                .border_1()
                .border_color(theme.border)
                .shadow_lg()
                .on_mouse_down(MouseButton::Left, |_, _, _| {
                    // Prevent closing when clicking inside
                })
                // Search Input Header
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_3()
                        .py_2()
                        .border_b_1()
                        .border_color(theme.border_muted)
                        .child(
                            div()
                                .text_size(px(14.0))
                                .text_color(theme.text_muted)
                                .child("🔍"),
                        )
                        .child(
                            div()
                                .flex_1()
                                .child(Input::new(search_input)),
                        )
                        .child(
                            div()
                                .px_1p5()
                                .py_0p5()
                                .rounded(px(3.0))
                                .bg(theme.panel_raised)
                                .text_size(px(10.0))
                                .text_color(theme.text_secondary)
                                .child("ESC"),
                        ),
                )
                // Filtered List Container
                .child(
                    div()
                        .flex_1()
                        .overflow_y_scrollbar()
                        .p_2()
                        .flex()
                        .flex_col()
                        .gap_1()
                        // Actions section
                        .children(if !matching_actions.is_empty() {
                            Some(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .px_2()
                                            .pt_1()
                                            .text_size(px(10.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.text_muted)
                                            .child("ACTIONS"),
                                    )
                                    .children(matching_actions.iter().map(|(act, title, shortcut)| {
                                        let action = *act;
                                        let on_act = on_select_action.clone();
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .p_2()
                                            .rounded(px(6.0))
                                            .hover(|s| s.bg(theme.panel_raised))
                                            .cursor_pointer()
                                            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                                                on_act(action, w, cx);
                                            })
                                            .child(
                                                div()
                                                    .text_size(px(12.5))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(theme.text_primary)
                                                    .child(title.to_string()),
                                            )
                                            .children(if !shortcut.is_empty() {
                                                Some(
                                                    div()
                                                        .px_1p5()
                                                        .py_0p5()
                                                        .rounded(px(3.0))
                                                        .bg(theme.panel_raised)
                                                        .border_1()
                                                        .border_color(theme.border_muted)
                                                        .text_size(px(10.0))
                                                        .text_color(theme.text_muted)
                                                        .child(shortcut.to_string()),
                                                )
                                            } else {
                                                None
                                            })
                                    })),
                            )
                        } else {
                            None
                        })
                        // Requests section
                        .children(if !matching_requests.is_empty() {
                            Some(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .px_2()
                                            .pt_2()
                                            .text_size(px(10.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.text_muted)
                                            .child("REQUESTS"),
                                    )
                                    .children(matching_requests.iter().map(|req| {
                                        let (method, name) = match &req {
                                            RequestItem::Http(r) => {
                                                let m = if matches!(r.method, HttpMethod::Ws) {
                                                    "WS"
                                                } else {
                                                    r.method.as_str()
                                                };
                                                (m, r.name.as_str())
                                            }
                                            RequestItem::Grpc(r) => ("GRPC", r.name.as_str()),
                                            RequestItem::GraphQL(r) => ("GQL", r.name.as_str()),
                                        };
                                        let method_color = theme.method_color(method);
                                        let r_item = req.clone();
                                        let on_sel = on_select_request.clone();

                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .p_2()
                                            .rounded(px(6.0))
                                            .hover(|s| s.bg(theme.panel_raised))
                                            .cursor_pointer()
                                            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                                                on_sel(r_item.clone(), w, cx);
                                            })
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .child(
                                                        div()
                                                            .px_1p5()
                                                            .py_0p5()
                                                            .rounded(px(3.0))
                                                            .text_size(px(9.0))
                                                            .font_weight(FontWeight::BOLD)
                                                            .text_color(method_color)
                                                            .child(method.to_uppercase()),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(12.0))
                                                            .text_color(theme.text_primary)
                                                            .child(name.to_string()),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(11.0))
                                                    .text_color(theme.text_muted)
                                                    .child("Jump to ↵"),
                                            )
                                    })),
                            )
                        } else {
                            None
                        })
                        // Empty search result notice
                        .children(if matching_actions.is_empty() && matching_requests.is_empty() {
                            Some(
                                div()
                                    .p_6()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(12.0))
                                    .text_color(theme.text_muted)
                                    .child(format!("No matching commands or requests for \"{}\"", query)),
                            )
                        } else {
                            None
                        }),
                ),
        )
}
