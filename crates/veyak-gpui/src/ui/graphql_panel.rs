use crate::theme::VeyakTheme;
use crate::ui::key_value_table::render_key_value_table;
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::*;
use veyak_models::{GraphQlRequest, GraphQlRequestType, GraphQlSchema, GraphQlTypeRef};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphQlSubtab {
    Query,
    Variables,
    Headers,
    Schema,
}

fn format_graphql_type_ref(t: &GraphQlTypeRef) -> String {
    match t.kind.as_str() {
        "NON_NULL" => {
            if let Some(inner) = &t.of_type {
                format!("{}!", format_graphql_type_ref(inner))
            } else {
                "Non-null".to_string()
            }
        }
        "LIST" => {
            if let Some(inner) = &t.of_type {
                format!("[{}]", format_graphql_type_ref(inner))
            } else {
                "[]".to_string()
            }
        }
        _ => t.name.clone().unwrap_or_else(|| t.kind.clone()),
    }
}

pub fn render_graphql_panel(
    theme: &VeyakTheme,
    req: &GraphQlRequest,
    active_subtab: GraphQlSubtab,
    query_input: &Entity<TextareaState>,
    variables_input: &Entity<TextareaState>,
    schema: Option<&GraphQlSchema>,
    is_introspecting: bool,
    on_select_subtab: impl Fn(GraphQlSubtab, &MouseDownEvent, &mut Window, &mut App) + 'static + Clone,
    on_introspect: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let subtabs = [
        (GraphQlSubtab::Query, "Query / Mutation"),
        (GraphQlSubtab::Variables, "Variables"),
        (GraphQlSubtab::Headers, "Headers"),
        (GraphQlSubtab::Schema, "Schema Docs"),
    ];

    let op_type_label = match req.request_type {
        GraphQlRequestType::Query => "QUERY",
        GraphQlRequestType::Mutation => "MUTATION",
        GraphQlRequestType::Subscription => "SUBSCRIPTION",
    };

    div()
        .flex()
        .flex_col()
        .size_full()
        .bg(theme.panel)
        // Top Toolbar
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
                // Operation type & name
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
                                .bg(theme.method_graphql)
                                .text_size(px(10.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme.bg)
                                .child(op_type_label),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme.text_primary)
                                .child(
                                    req.operation_name
                                        .as_deref()
                                        .unwrap_or("Anonymous Operation")
                                        .to_string(),
                                ),
                        ),
                )
                // Introspect Action Button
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
                            on_introspect(e, w, cx);
                        })
                        .child(if is_introspecting {
                            "⚡ Introspecting..."
                        } else {
                            "⚡ Introspect Schema"
                        }),
                ),
        )
        // Subtabs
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
                    GraphQlSubtab::Query => div()
                        .p_4()
                        .flex()
                        .flex_col()
                        .size_full()
                        .gap_2()
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(theme.text_secondary)
                                .child("GraphQL Query / Mutation Document"),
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
                                .child(Textarea::new(query_input)),
                        )
                        .into_any_element(),
                    GraphQlSubtab::Variables => div()
                        .p_4()
                        .flex()
                        .flex_col()
                        .size_full()
                        .gap_2()
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(theme.text_secondary)
                                .child("Query Variables (JSON)"),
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
                                .child(Textarea::new(variables_input)),
                        )
                        .into_any_element(),
                    GraphQlSubtab::Headers => render_key_value_table(
                        theme,
                        "Header",
                        &req.headers,
                        |_, _, _, _| {},
                        |_, _, _, _| {},
                        |_, _, _| {},
                    )
                    .into_any_element(),
                    GraphQlSubtab::Schema => {
                        if let Some(s) = schema {
                            let user_types: Vec<_> = s.types.iter().filter(|t| !t.name.starts_with("__")).collect();
                            let system_types: Vec<_> = s.types.iter().filter(|t| t.name.starts_with("__")).collect();

                            div()
                                .p_4()
                                .flex()
                                .flex_col()
                                .gap_4()
                                .size_full()
                                .overflow_y_scrollbar()
                                // Header & Roots Summary
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_2()
                                        .p_3()
                                        .rounded(px(6.0))
                                        .bg(theme.panel_raised)
                                        .border_1()
                                        .border_color(theme.border_muted)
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
                                                        .child(format!("GraphQL Schema ({} types)", s.types.len())),
                                                )
                                                .child(
                                                    if is_introspecting {
                                                        div()
                                                            .text_size(px(11.0))
                                                            .text_color(theme.primary)
                                                            .child("Introspecting...")
                                                    } else {
                                                        div()
                                                            .text_size(px(11.0))
                                                            .text_color(theme.text_muted)
                                                            .child(format!("{} user types, {} system types", user_types.len(), system_types.len()))
                                                    }
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_4()
                                                .text_size(px(11.0))
                                                .child(div().flex().gap_1().child(div().text_color(theme.text_muted).child("Query:")).child(div().text_color(theme.method_get).font_weight(FontWeight::BOLD).child(s.query_type.clone().unwrap_or_else(|| "None".to_string()))))
                                                .child(div().flex().gap_1().child(div().text_color(theme.text_muted).child("Mutation:")).child(div().text_color(theme.method_post).font_weight(FontWeight::BOLD).child(s.mutation_type.clone().unwrap_or_else(|| "None".to_string()))))
                                                .child(div().flex().gap_1().child(div().text_color(theme.text_muted).child("Subscription:")).child(div().text_color(theme.method_graphql).font_weight(FontWeight::BOLD).child(s.subscription_type.clone().unwrap_or_else(|| "None".to_string())))),
                                        ),
                                )
                                // Type List
                                .children(user_types.into_iter().chain(system_types.into_iter()).map(|t| {
                                    let kind_color = match t.kind.as_str() {
                                        "OBJECT" => theme.primary,
                                        "SCALAR" => theme.method_get,
                                        "ENUM" => theme.method_put,
                                        "INPUT_OBJECT" => theme.method_patch,
                                        _ => theme.text_secondary,
                                    };

                                    div()
                                        .p_3()
                                        .rounded(px(6.0))
                                        .bg(theme.panel_raised)
                                        .border_1()
                                        .border_color(theme.border_muted)
                                        .flex()
                                        .flex_col()
                                        .gap_2()
                                        // Type Header
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .justify_between()
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap_2()
                                                        .child(
                                                            div()
                                                                .text_size(px(13.0))
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(theme.text_primary)
                                                                .child(t.name.clone()),
                                                        )
                                                        .child(
                                                            div()
                                                                .px_1p5()
                                                                .py_0p5()
                                                                .rounded(px(3.0))
                                                                .bg(theme.bg)
                                                                .border_1()
                                                                .border_color(theme.border_muted)
                                                                .text_size(px(9.0))
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(kind_color)
                                                                .child(t.kind.clone()),
                                                        ),
                                                ),
                                        )
                                        // Description if present
                                        .children(t.description.as_ref().map(|d| {
                                            div()
                                                .text_size(px(11.0))
                                                .text_color(theme.text_muted)
                                                .child(d.clone())
                                        }))
                                        // Fields
                                        .children(if !t.fields.is_empty() {
                                            Some(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_1()
                                                    .pl_2()
                                                    .border_l_2()
                                                    .border_color(theme.border_muted)
                                                    .children(t.fields.iter().map(|f| {
                                                        let args_str = if f.args.is_empty() {
                                                            String::new()
                                                        } else {
                                                            let args_joined = f
                                                                .args
                                                                .iter()
                                                                .map(|a| format!("{}: {}", a.name, format_graphql_type_ref(&a.type_ref)))
                                                                .collect::<Vec<_>>()
                                                                .join(", ");
                                                            format!("({})", args_joined)
                                                        };
                                                        let return_type = format_graphql_type_ref(&f.type_ref);

                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap_1()
                                                            .text_size(px(11.0))
                                                            .font_family("monospace")
                                                            .child(
                                                                div()
                                                                    .text_color(theme.text_primary)
                                                                    .child(f.name.clone()),
                                                            )
                                                            .children(if !args_str.is_empty() {
                                                                Some(
                                                                    div()
                                                                        .text_color(theme.text_secondary)
                                                                        .child(args_str),
                                                                )
                                                            } else {
                                                                None
                                                            })
                                                            .child(
                                                                div()
                                                                    .text_color(theme.text_muted)
                                                                    .child(":"),
                                                            )
                                                            .child(
                                                                div()
                                                                    .text_color(theme.primary)
                                                                    .child(return_type),
                                                            )
                                                    })),
                                            )
                                        } else {
                                            None
                                        })
                                        // Input fields
                                        .children(if !t.input_fields.is_empty() {
                                            Some(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_1()
                                                    .pl_2()
                                                    .border_l_2()
                                                    .border_color(theme.border_muted)
                                                    .children(t.input_fields.iter().map(|f| {
                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap_1()
                                                            .text_size(px(11.0))
                                                            .font_family("monospace")
                                                            .child(
                                                                div()
                                                                    .text_color(theme.text_primary)
                                                                    .child(f.name.clone()),
                                                            )
                                                            .child(
                                                                div()
                                                                    .text_color(theme.text_muted)
                                                                    .child(":"),
                                                            )
                                                            .child(
                                                                div()
                                                                    .text_color(theme.primary)
                                                                    .child(format_graphql_type_ref(&f.type_ref)),
                                                            )
                                                    })),
                                            )
                                        } else {
                                            None
                                        })
                                        // Enum values
                                        .children(if !t.enum_values.is_empty() {
                                            Some(
                                                div()
                                                    .flex()
                                                    .flex_wrap()
                                                    .gap_1()
                                                    .children(t.enum_values.iter().map(|ev| {
                                                        div()
                                                            .px_2()
                                                            .py_0p5()
                                                            .rounded(px(3.0))
                                                            .bg(theme.bg)
                                                            .border_1()
                                                            .border_color(theme.border_muted)
                                                            .text_size(px(10.0))
                                                            .font_family("monospace")
                                                            .text_color(theme.method_put)
                                                            .child(ev.name.clone())
                                                    })),
                                            )
                                        } else {
                                            None
                                        })
                                }))
                                .into_any_element()
                        } else {
                            div()
                                .p_4()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(
                                    div()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.text_primary)
                                        .child("GraphQL Schema Explorer"),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(theme.text_muted)
                                        .child("No schema introspected yet. Click '⚡ Introspect Schema' to fetch and browse types, queries, and mutations."),
                                )
                                .into_any_element()
                        }
                    }
                }),
        )
}
