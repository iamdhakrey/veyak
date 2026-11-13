use crate::state::tabs::{RequestSubtab, RequestTab};
use crate::theme::VeyakTheme;
use crate::ui::graphql_panel::{render_graphql_panel, GraphQlSubtab};
use crate::ui::grpc_panel::{render_grpc_panel, GrpcSubtab};
use crate::ui::key_value_table::render_key_value_table;
use crate::ui::ws_panel::{render_ws_panel, WsFrameItem};
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::*;
use std::rc::Rc;
use veyak_models::{GraphQlSchema, GrpcMethodType, GrpcService, HttpMethod, RequestItem};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptHookTab {
    PreRequest,
    PostRequest,
}

pub struct RequestPanelProps<'a> {
    pub theme: &'a VeyakTheme,
    pub tab: &'a RequestTab,
    pub body_input: &'a Entity<TextareaState>,
    pub grpc_message_input: &'a Entity<TextareaState>,
    pub graphql_query_input: &'a Entity<TextareaState>,
    pub graphql_variables_input: &'a Entity<TextareaState>,
    pub ws_message_input: &'a Entity<TextareaState>,
    pub pre_script_input: &'a Entity<TextareaState>,
    pub post_script_input: &'a Entity<TextareaState>,
    pub script_hook_tab: ScriptHookTab,
    pub is_ws_connected: bool,
    pub ws_frames: &'a [WsFrameItem],
    pub grpc_subtab: GrpcSubtab,
    pub graphql_subtab: GraphQlSubtab,
    pub grpc_services: &'a [GrpcService],
    pub is_grpc_reflecting: bool,
    pub graphql_schema: Option<&'a GraphQlSchema>,
    pub is_graphql_introspecting: bool,
}

pub struct RequestPanelCallbacks {
    pub on_select_subtab: Rc<dyn Fn(RequestSubtab, &MouseDownEvent, &mut Window, &mut App)>,
    pub on_select_script_hook: Rc<dyn Fn(ScriptHookTab, &MouseDownEvent, &mut Window, &mut App)>,
    pub on_toggle_param: Rc<dyn Fn(usize, &MouseDownEvent, &mut Window, &mut App)>,
    pub on_delete_param: Rc<dyn Fn(usize, &MouseDownEvent, &mut Window, &mut App)>,
    pub on_add_param: Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>,
    pub on_toggle_header: Rc<dyn Fn(usize, &MouseDownEvent, &mut Window, &mut App)>,
    pub on_delete_header: Rc<dyn Fn(usize, &MouseDownEvent, &mut Window, &mut App)>,
    pub on_add_header: Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>,
    pub on_select_grpc_subtab: Rc<dyn Fn(GrpcSubtab, &MouseDownEvent, &mut Window, &mut App)>,
    pub on_grpc_reflect: Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>,
    pub on_select_grpc_method:
        Rc<dyn Fn(String, String, GrpcMethodType, &MouseDownEvent, &mut Window, &mut App)>,
    pub on_select_graphql_subtab: Rc<dyn Fn(GraphQlSubtab, &MouseDownEvent, &mut Window, &mut App)>,
    pub on_graphql_introspect: Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>,
    pub on_ws_toggle_connect: Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>,
    pub on_ws_send_message: Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>,
}

pub fn render_request_panel(
    props: RequestPanelProps<'_>,
    callbacks: RequestPanelCallbacks,
) -> impl IntoElement {
    let theme = props.theme;
    let tab = props.tab;

    match &tab.request {
        RequestItem::Http(r) if r.method == HttpMethod::Ws => {
            let toggle_connect = callbacks.on_ws_toggle_connect.clone();
            let send_msg = callbacks.on_ws_send_message.clone();

            render_ws_panel(
                theme,
                props.is_ws_connected,
                props.ws_frames,
                props.ws_message_input,
                move |e, w, cx| toggle_connect(e, w, cx),
                move |e, w, cx| send_msg(e, w, cx),
            )
            .into_any_element()
        }
        RequestItem::Grpc(r) => {
            let select_grpc = callbacks.on_select_grpc_subtab.clone();
            let reflect = callbacks.on_grpc_reflect.clone();
            let select_method = callbacks.on_select_grpc_method.clone();

            render_grpc_panel(
                theme,
                r,
                props.grpc_subtab,
                props.grpc_message_input,
                props.grpc_services,
                props.is_grpc_reflecting,
                move |s, e, w, cx| select_grpc(s, e, w, cx),
                move |e, w, cx| reflect(e, w, cx),
                move |svc, mth, mth_t, e, w, cx| select_method(svc, mth, mth_t, e, w, cx),
            )
            .into_any_element()
        }
        RequestItem::GraphQL(r) => {
            let select_gql = callbacks.on_select_graphql_subtab.clone();
            let introspect = callbacks.on_graphql_introspect.clone();

            render_graphql_panel(
                theme,
                r,
                props.graphql_subtab,
                props.graphql_query_input,
                props.graphql_variables_input,
                props.graphql_schema,
                props.is_graphql_introspecting,
                move |s, e, w, cx| select_gql(s, e, w, cx),
                move |e, w, cx| introspect(e, w, cx),
            )
            .into_any_element()
        }
        RequestItem::Http(r) => {
            let subtabs = [
                (RequestSubtab::Params, "Params"),
                (RequestSubtab::Headers, "Headers"),
                (RequestSubtab::Auth, "Auth"),
                (RequestSubtab::Body, "Body"),
                (RequestSubtab::Scripts, "Scripts"),
                (RequestSubtab::Cookies, "Cookies"),
            ];

            let on_select = callbacks.on_select_subtab.clone();

            div()
                .flex()
                .flex_col()
                .size_full()
                .bg(theme.panel)
                // Subtab Navigation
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
                            let is_active = tab.active_subtab == *subtab;
                            let s = *subtab;
                            let cb = on_select.clone();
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
                        .child(match tab.active_subtab {
                            RequestSubtab::Params => {
                                let toggle = callbacks.on_toggle_param.clone();
                                let delete = callbacks.on_delete_param.clone();
                                let add = callbacks.on_add_param.clone();
                                render_key_value_table(
                                    theme,
                                    "Param",
                                    &r.params,
                                    move |idx, e, w, cx| toggle(idx, e, w, cx),
                                    move |idx, e, w, cx| delete(idx, e, w, cx),
                                    move |e, w, cx| add(e, w, cx),
                                )
                                .into_any_element()
                            }
                            RequestSubtab::Headers => {
                                let toggle = callbacks.on_toggle_header.clone();
                                let delete = callbacks.on_delete_header.clone();
                                let add = callbacks.on_add_header.clone();
                                render_key_value_table(
                                    theme,
                                    "Header",
                                    &r.headers,
                                    move |idx, e, w, cx| toggle(idx, e, w, cx),
                                    move |idx, e, w, cx| delete(idx, e, w, cx),
                                    move |e, w, cx| add(e, w, cx),
                                )
                                .into_any_element()
                            }
                            RequestSubtab::Auth => div()
                                .p_4()
                                .flex()
                                .flex_col()
                                .gap_3()
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(theme.text_secondary)
                                        .child("Authentication Type"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .gap_2()
                                        .child(
                                            div()
                                                .px_3()
                                                .py_1p5()
                                                .rounded(px(4.0))
                                                .bg(theme.panel_raised)
                                                .border_1()
                                                .border_color(theme.border)
                                                .text_size(px(12.0))
                                                .text_color(theme.text_primary)
                                                .child(format!("Type: {:?}", r.auth.auth_type)),
                                        ),
                                )
                                .into_any_element(),
                            RequestSubtab::Body => div()
                                .p_4()
                                .flex()
                                .flex_col()
                                .size_full()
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
                                                .child("Request Body (JSON / Raw)"),
                                        ),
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
                                        .child(Textarea::new(props.body_input)),
                                )
                                .into_any_element(),
                            RequestSubtab::Scripts => {
                                let on_hook = callbacks.on_select_script_hook.clone();
                                let is_pre = props.script_hook_tab == ScriptHookTab::PreRequest;

                                div()
                                    .p_4()
                                    .flex()
                                    .flex_col()
                                    .size_full()
                                    .gap_3()
                                    // Script hook toggle bar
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
                                                    .child({
                                                        let on_hook = on_hook.clone();
                                                        div()
                                                            .px_3()
                                                            .py_1()
                                                            .rounded(px(4.0))
                                                            .text_size(px(12.0))
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .cursor_pointer()
                                                            .bg(if is_pre { theme.primary } else { theme.panel_raised })
                                                            .text_color(if is_pre { theme.panel } else { theme.text_secondary })
                                                            .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                                                on_hook(ScriptHookTab::PreRequest, e, w, cx);
                                                            })
                                                            .child("Pre-request Script")
                                                    })
                                                    .child({
                                                        let on_hook = on_hook.clone();
                                                        div()
                                                            .px_3()
                                                            .py_1()
                                                            .rounded(px(4.0))
                                                            .text_size(px(12.0))
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .cursor_pointer()
                                                            .bg(if !is_pre { theme.primary } else { theme.panel_raised })
                                                            .text_color(if !is_pre { theme.panel } else { theme.text_secondary })
                                                            .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                                                on_hook(ScriptHookTab::PostRequest, e, w, cx);
                                                            })
                                                            .child("Post-request Tests & Scripts")
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .px_2()
                                                    .py_0p5()
                                                    .rounded(px(3.0))
                                                    .bg(theme.panel_raised)
                                                    .border_1()
                                                    .border_color(theme.border_muted)
                                                    .text_size(px(10.0))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(theme.method_post)
                                                    .child("QuickJS ES2020"),
                                            ),
                                    )
                                    // Info / cheatsheet
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(theme.text_muted)
                                            .child(if is_pre {
                                                "Pre-request scripts run before request is sent. Use `pm.environment.set(\"key\", \"val\")` or `veyak.environment.set(...)` to update variables."
                                            } else {
                                                "Post-request scripts run after response is received. Use `pm.test(\"Status is 200\", () => pm.response.to.have.status(200));` to run assertions."
                                            }),
                                    )
                                    // Script Editor Textarea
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
                                            .child(if is_pre {
                                                Textarea::new(props.pre_script_input)
                                            } else {
                                                Textarea::new(props.post_script_input)
                                            }),
                                    )
                                    .into_any_element()
                            }
                            _ => div()
                                .p_4()
                                .text_size(px(12.0))
                                .text_color(theme.text_muted)
                                .child("Panel details")
                                .into_any_element(),
                        }),
                )
                .into_any_element()
        }
    }
}
