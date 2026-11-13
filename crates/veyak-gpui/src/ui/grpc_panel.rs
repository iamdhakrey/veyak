use crate::theme::VeyakTheme;
use crate::ui::key_value_table::render_key_value_table;
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::*;
use veyak_models::{GrpcMethodType, GrpcRequest, GrpcService, GrpcStreamType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrpcSubtab {
    Message,
    Metadata,
    Services,
}

pub fn render_grpc_panel(
    theme: &VeyakTheme,
    req: &GrpcRequest,
    active_subtab: GrpcSubtab,
    message_input: &Entity<TextareaState>,
    services: &[GrpcService],
    is_reflecting: bool,
    on_select_subtab: impl Fn(GrpcSubtab, &MouseDownEvent, &mut Window, &mut App) + 'static + Clone,
    on_reflect: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_select_method: impl Fn(String, String, GrpcMethodType, &MouseDownEvent, &mut Window, &mut App) + 'static + Clone,
) -> impl IntoElement {
    let subtabs = [
        (GrpcSubtab::Message, "Message (JSON)"),
        (GrpcSubtab::Metadata, "Metadata"),
        (GrpcSubtab::Services, "Services & Methods"),
    ];

    let method_type_badge = match req.method_type {
        GrpcMethodType::Unary => "UNARY",
        GrpcMethodType::ClientStreaming => "CLIENT STREAM",
        GrpcMethodType::ServerStreaming => "SERVER STREAM",
        GrpcMethodType::BidirectionalStreaming => "BIDI STREAM",
    };

    div()
        .flex()
        .flex_col()
        .size_full()
        .bg(theme.panel)
        // Top Toolbar: Service / Method & Reflection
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
                // Service & Method info
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .px_2()
                                .py_0p5()
                                .rounded(px(4.0))
                                .bg(theme.method_grpc)
                                .text_size(px(10.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme.bg)
                                .child(method_type_badge),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme.text_primary)
                                .child(if req.service.is_empty() {
                                    "No service selected".to_string()
                                } else {
                                    format!("{}/{}", req.service, req.method)
                                }),
                        ),
                )
                // Reflect Action Button
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .px_3()
                        .py_1()
                        .rounded(px(4.0))
                        .bg(theme.primary)
                        .hover(|s| s.bg(theme.primary_hover))
                        .cursor_pointer()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.panel)
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            on_reflect(e, w, cx);
                        })
                        .child(if is_reflecting {
                            "⚡ Reflecting..."
                        } else {
                            "⚡ Reflect Server"
                        }),
                ),
        )
        // Subtab Switcher
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .px_3()
                .h(px(32.0))
                .border_b_1()
                .border_color(theme.border_muted)
                .bg(theme.panel)
                .children(subtabs.iter().map(|(subtab, label)| {
                    let is_active = active_subtab == *subtab;
                    let s = *subtab;
                    let cb = on_select_subtab.clone();
                    div()
                        .px_2p5()
                        .py_1()
                        .rounded(px(4.0))
                        .text_size(px(12.0))
                        .cursor_pointer()
                        .bg(if is_active {
                            theme.panel_raised
                        } else {
                            theme.transparent
                        })
                        .text_color(if is_active {
                            theme.text_primary
                        } else {
                            theme.text_secondary
                        })
                        .hover(|st| st.text_color(theme.text_primary))
                        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                            cb(s, e, w, cx);
                        })
                        .child(label.to_string())
                })),
        )
        // Subtab Content
        .child(
            div()
                .flex_1()
                .overflow_hidden()
                .child(match active_subtab {
                    GrpcSubtab::Message => div()
                        .p_4()
                        .flex()
                        .flex_col()
                        .size_full()
                        .gap_2()
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(theme.text_secondary)
                                .child("Protobuf Message Payload (JSON Schema Validated)"),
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
                                .child(Textarea::new(message_input)),
                        )
                        .into_any_element(),
                    GrpcSubtab::Metadata => render_key_value_table(
                        theme,
                        "Metadata",
                        &req.metadata,
                        |_, _, _, _| {},
                        |_, _, _, _| {},
                        |_, _, _| {},
                    )
                    .into_any_element(),
                    GrpcSubtab::Services => {
                        let on_select = on_select_method.clone();
                        div()
                            .p_4()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .size_full()
                            .overflow_y_scrollbar()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.text_primary)
                                            .child(format!("Discovered Services ({})", services.len())),
                                    )
                                    .child(
                                        if is_reflecting {
                                            div()
                                                .text_size(px(11.0))
                                                .text_color(theme.primary)
                                                .child("Reflecting server reflection API...")
                                        } else {
                                            div()
                                                .text_size(px(11.0))
                                                .text_color(theme.text_muted)
                                                .child("Click a method to select")
                                        }
                                    ),
                            )
                            .children(if services.is_empty() {
                                vec![div()
                                    .p_4()
                                    .rounded(px(6.0))
                                    .bg(theme.panel_raised)
                                    .border_1()
                                    .border_color(theme.border_muted)
                                    .text_size(px(12.0))
                                    .text_color(theme.text_muted)
                                    .child("No services reflected yet. Click '⚡ Reflect Server' above to query your gRPC server.")
                                    .into_any_element()]
                            } else {
                                services
                                    .iter()
                                    .map(|svc| {
                                        let svc_name = svc.name.clone();
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1p5()
                                            .p_3()
                                            .rounded(px(6.0))
                                            .bg(theme.bg)
                                            .border_1()
                                            .border_color(theme.border_muted)
                                            .child(
                                                div()
                                                    .text_size(px(12.0))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(theme.text_primary)
                                                    .child(format!("Service: {}", svc.name)),
                                            )
                                            .children(svc.methods.iter().map(|m| {
                                                let on_select = on_select.clone();
                                                let s_name = svc_name.clone();
                                                let m_name = m.name.clone();
                                                let m_type = match m.stream_type {
                                                    GrpcStreamType::Unary => GrpcMethodType::Unary,
                                                    GrpcStreamType::ClientStream => {
                                                        GrpcMethodType::ClientStreaming
                                                    }
                                                    GrpcStreamType::ServerStream => {
                                                        GrpcMethodType::ServerStreaming
                                                    }
                                                    GrpcStreamType::BidiStream => {
                                                        GrpcMethodType::BidirectionalStreaming
                                                    }
                                                };
                                                let is_current = req.service == s_name && req.method == m_name;

                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .px_2()
                                                    .py_1()
                                                    .rounded(px(4.0))
                                                    .bg(if is_current {
                                                        theme.panel_raised
                                                    } else {
                                                        theme.transparent
                                                    })
                                                    .border_1()
                                                    .border_color(if is_current {
                                                        theme.primary
                                                    } else {
                                                        theme.transparent
                                                    })
                                                    .hover(|s| s.bg(theme.panel_raised))
                                                    .cursor_pointer()
                                                    .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                                        on_select(s_name.clone(), m_name.clone(), m_type, e, w, cx);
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
                                                                    .bg(theme.panel_raised)
                                                                    .text_size(px(9.0))
                                                                    .font_weight(FontWeight::BOLD)
                                                                    .text_color(theme.primary)
                                                                    .child(match m.stream_type {
                                                                        GrpcStreamType::Unary => "UNARY",
                                                                        GrpcStreamType::ClientStream => "CLIENT",
                                                                        GrpcStreamType::ServerStream => "SERVER",
                                                                        GrpcStreamType::BidiStream => "BIDI",
                                                                    }),
                                                            )
                                                            .child(
                                                                div()
                                                                    .text_size(px(12.0))
                                                                    .text_color(theme.text_primary)
                                                                    .child(m.name.clone()),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(10.0))
                                                            .text_color(theme.text_muted)
                                                            .child(format!("{} → {}", m.request_type, m.response_type)),
                                                    )
                                            }))
                                            .into_any_element()
                                    })
                                    .collect()
                            })
                            .into_any_element()
                    }
                }),
        )
}
