mod state;
mod theme;
mod ui;

use state::{RequestSubtab, ResponseSubtab, TabsState, WorkspaceState};
use theme::VeyakTheme;
use ui::code_snippet_modal::{generate_snippet, render_code_snippet_modal, SnippetLang};
use ui::command_palette::{render_command_palette, PaletteAction};
use ui::graphql_panel::GraphQlSubtab;
use ui::grpc_panel::GrpcSubtab;
use ui::import_export_modal::{render_import_export_modal, ImportExportTab};
use ui::request_panel::{RequestPanelCallbacks, RequestPanelProps, ScriptHookTab};
use ui::sidebar::{
    render_collection_row, render_folder_row, render_request_row, render_sidebar_header,
    render_workspace_selector,
};
use ui::ws_panel::{WsFrameDirection, WsFrameItem};
use ui::*;

use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::rc::Rc;
use veyak_models::{GraphQlSchema, GrpcMethodType, GrpcService, RequestItem};

actions!(
    veyak,
    [
        SendRequest,
        SaveRequest,
        CloseTab,
        NewRequest,
        ToggleSidebar,
        ToggleCommandPalette,
        OpenCodeModal,
        OpenImportModal,
    ]
);

static TOKIO_RUNTIME: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();

pub fn tokio_runtime() -> &'static tokio::runtime::Runtime {
    TOKIO_RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("failed to start tokio runtime")
    })
}

pub struct VeyakApp {
    pub workspace: WorkspaceState,
    pub tabs: TabsState,
    pub theme: VeyakTheme,
    pub is_sidebar_open: bool,
    pub is_command_palette_open: bool,
    pub is_workspace_modal_open: bool,
    pub is_env_modal_open: bool,
    pub is_settings_modal_open: bool,
    pub is_code_modal_open: bool,
    pub is_import_modal_open: bool,
    pub selected_snippet_lang: SnippetLang,
    pub import_export_tab: ImportExportTab,
    pub url_input: Entity<InputState>,
    pub body_input: Entity<TextareaState>,
    pub new_workspace_input: Entity<InputState>,
    pub grpc_message_input: Entity<TextareaState>,
    pub graphql_query_input: Entity<TextareaState>,
    pub graphql_variables_input: Entity<TextareaState>,
    pub ws_message_input: Entity<TextareaState>,
    pub pre_script_input: Entity<TextareaState>,
    pub post_script_input: Entity<TextareaState>,
    pub script_hook_tab: ScriptHookTab,
    pub palette_input: Entity<InputState>,
    pub snippet_input: Entity<TextareaState>,
    pub import_input: Entity<TextareaState>,
    pub export_preview_input: Entity<TextareaState>,
    pub is_ws_connected: bool,
    pub active_ws_connection_id: Option<String>,
    pub ws_frames: Vec<WsFrameItem>,
    pub grpc_subtab: GrpcSubtab,
    pub grpc_services: Vec<GrpcService>,
    pub is_grpc_reflecting: bool,
    pub graphql_subtab: GraphQlSubtab,
    pub graphql_schema: Option<GraphQlSchema>,
    pub is_graphql_introspecting: bool,
    pub synced_tab_id: Option<String>,
    pub focus_handle: FocusHandle,
}

impl VeyakApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let workspace = WorkspaceState::init().unwrap_or_else(|e| {
            eprintln!("Failed to init workspace: {e}");
            panic!("workspace init failed");
        });

        let mut tabs = TabsState::default();

        // If there's an initial request, open it
        if let Some(col_tree) = workspace.collection_trees.first() {
            if let Some(first_req) = col_tree.requests.first() {
                tabs.open_request(first_req.clone());
            } else if let Some(first_folder) = col_tree.folders.first() {
                if let Some(first_req) = first_folder.requests.first() {
                    tabs.open_request(first_req.clone());
                }
            }
        }

        let initial_url = tabs.active_tab().map(|t| t.url()).unwrap_or_default();
        let initial_body = tabs
            .active_tab()
            .and_then(|t| match &t.request {
                RequestItem::Http(r) => r.body.raw.clone(),
                _ => None,
            })
            .unwrap_or_default();

        let initial_grpc_msg = tabs
            .active_tab()
            .and_then(|t| match &t.request {
                RequestItem::Grpc(r) => Some(r.message.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "{\n  \n}".into());

        let initial_gql_query = tabs
            .active_tab()
            .and_then(|t| match &t.request {
                RequestItem::GraphQL(r) => Some(r.query.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "query {\n  __typename\n}".into());

        let initial_gql_vars = tabs
            .active_tab()
            .and_then(|t| match &t.request {
                RequestItem::GraphQL(r) => Some(r.variables.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "{\n  \n}".into());

        let url_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("https://api.example.com/v1/...")
                .default_value(initial_url)
        });

        let body_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("{\n  \"key\": \"value\"\n}")
                .default_value(initial_body)
        });

        let grpc_message_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("{\n  \"greeting\": \"Hello World\"\n}")
                .default_value(initial_grpc_msg)
        });

        let graphql_query_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("query GetUser {\n  user(id: \"1\") {\n    id\n    name\n  }\n}")
                .default_value(initial_gql_query)
        });

        let graphql_variables_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("{\n  \"id\": \"123\"\n}")
                .default_value(initial_gql_vars)
        });

        let ws_message_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("{\n  \"event\": \"ping\"\n}")
                .default_value("{\n  \"action\": \"ping\"\n}")
        });

        let snippet_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("// Code snippet will appear here")
                .default_value("")
        });

        let import_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("curl -X POST https://api.example.com/v1 -d '{\"hello\": \"world\"}'")
                .default_value("")
        });

        let export_preview_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("{\n  \"info\": { ... }\n}")
                .default_value("")
        });

        let new_workspace_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("New workspace name...")
                .default_value("")
        });

        let pre_script_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("// Pre-request JavaScript hook\npm.environment.set(\"token\", \"xyz\");")
                .default_value("")
        });

        let post_script_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("// Post-request tests & JavaScript hook\npm.test(\"Status code is 200\", () => {\n  pm.response.to.have.status(200);\n});")
                .default_value("")
        });

        let palette_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Type a command or search requests...")
                .default_value("")
        });

        let active_id = tabs.active_tab_id.clone();
        let focus_handle = cx.focus_handle();

        Self {
            workspace,
            tabs,
            theme: VeyakTheme::default(),
            is_sidebar_open: true,
            is_command_palette_open: false,
            is_workspace_modal_open: false,
            is_env_modal_open: false,
            is_settings_modal_open: false,
            is_code_modal_open: false,
            is_import_modal_open: false,
            selected_snippet_lang: SnippetLang::Curl,
            import_export_tab: ImportExportTab::Import,
            url_input,
            body_input,
            new_workspace_input,
            grpc_message_input,
            graphql_query_input,
            graphql_variables_input,
            ws_message_input,
            pre_script_input,
            post_script_input,
            script_hook_tab: ScriptHookTab::PreRequest,
            palette_input,
            snippet_input,
            import_input,
            export_preview_input,
            is_ws_connected: false,
            active_ws_connection_id: None,
            ws_frames: Vec::new(),
            grpc_subtab: GrpcSubtab::Message,
            grpc_services: Vec::new(),
            is_grpc_reflecting: false,
            graphql_subtab: GraphQlSubtab::Query,
            graphql_schema: None,
            is_graphql_introspecting: false,
            synced_tab_id: active_id,
            focus_handle,
        }
    }

    pub fn sync_inputs_for_active_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.synced_tab_id != self.tabs.active_tab_id {
            self.synced_tab_id = self.tabs.active_tab_id.clone();
            if let Some(tab) = self.tabs.active_tab() {
                let url = tab.url();
                let body = match &tab.request {
                    RequestItem::Http(r) => r.body.raw.clone().unwrap_or_default(),
                    _ => String::new(),
                };
                let (pre_script, post_script) = match &tab.request {
                    RequestItem::Http(r) => (
                        r.pre_request_script.clone().unwrap_or_default(),
                        r.post_request_script.clone().unwrap_or_default(),
                    ),
                    _ => (String::new(), String::new()),
                };
                let grpc_msg = match &tab.request {
                    RequestItem::Grpc(r) => r.message.clone(),
                    _ => String::new(),
                };
                let gql_query = match &tab.request {
                    RequestItem::GraphQL(r) => r.query.clone(),
                    _ => String::new(),
                };
                let gql_vars = match &tab.request {
                    RequestItem::GraphQL(r) => r.variables.clone(),
                    _ => String::new(),
                };

                self.url_input.update(cx, |state, cx| {
                    state.set_value(url, window, cx);
                });

                self.body_input.update(cx, |state, cx| {
                    state.set_value(body, window, cx);
                });

                self.pre_script_input.update(cx, |state, cx| {
                    state.set_value(pre_script, window, cx);
                });

                self.post_script_input.update(cx, |state, cx| {
                    state.set_value(post_script, window, cx);
                });

                if !grpc_msg.is_empty() {
                    self.grpc_message_input.update(cx, |state, cx| {
                        state.set_value(grpc_msg, window, cx);
                    });
                }

                if !gql_query.is_empty() {
                    self.graphql_query_input.update(cx, |state, cx| {
                        state.set_value(gql_query, window, cx);
                    });
                }

                if !gql_vars.is_empty() {
                    self.graphql_variables_input.update(cx, |state, cx| {
                        state.set_value(gql_vars, window, cx);
                    });
                }

                let code = generate_snippet(self.selected_snippet_lang, &tab.request);
                self.snippet_input.update(cx, |state, cx| {
                    state.set_value(code, window, cx);
                });
            }
        }
    }

    pub fn update_code_snippet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(tab) = self.tabs.active_tab() {
            let code = generate_snippet(self.selected_snippet_lang, &tab.request);
            self.snippet_input.update(cx, |state, cx| {
                state.set_value(code, window, cx);
            });
        }
    }

    pub fn update_export_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let json = if let Some(ref ws) = self.workspace.active_workspace {
            veyak_core::services::import_export::export_workspace(
                &self.workspace.data_dir,
                &ws.id,
                veyak_models::ExportFormat::Veyak,
            )
            .unwrap_or_default()
        } else {
            String::new()
        };
        self.export_preview_input.update(cx, |state, cx| {
            state.set_value(json, window, cx);
        });
    }

    pub fn select_request_subtab(&mut self, subtab: RequestSubtab) {
        if let Some(t) = self.tabs.active_tab_mut() {
            t.active_subtab = subtab;
        }
    }

    pub fn select_response_subtab(&mut self, subtab: ResponseSubtab) {
        if let Some(t) = self.tabs.active_tab_mut() {
            t.active_response_subtab = subtab;
        }
    }

    pub fn switch_workspace(&mut self, ws_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Ok(()) = self.workspace.set_active_workspace(ws_id) {
            self.tabs.tabs.clear();
            self.tabs.active_tab_id = None;
            self.synced_tab_id = None;

            if let Some(col_tree) = self.workspace.collection_trees.first() {
                if let Some(first_req) = col_tree.requests.first() {
                    self.tabs.open_request(first_req.clone());
                } else if let Some(first_folder) = col_tree.folders.first() {
                    if let Some(first_req) = first_folder.requests.first() {
                        self.tabs.open_request(first_req.clone());
                    }
                }
            }
            self.sync_inputs_for_active_tab(window, cx);
            self.is_workspace_modal_open = false;
        }
    }

    pub fn open_request_by_id(&mut self, req_id: &str) {
        for tree in &self.workspace.collection_trees {
            if let Some(req) = tree.requests.iter().find(|r| r.id() == req_id) {
                self.tabs.open_request(req.clone());
                return;
            }
            for folder in &tree.folders {
                if let Some(req) = folder.requests.iter().find(|r| r.id() == req_id) {
                    self.tabs.open_request(req.clone());
                    return;
                }
            }
        }
    }

    pub fn send_active_request(&mut self, cx: &mut Context<Self>) {
        // Sync URL and body from inputs before sending
        let current_url = self.url_input.read(cx).value().to_string();
        let current_body = self.body_input.read(cx).value().to_string();

        if let Some(tab) = self.tabs.active_tab_mut() {
            if tab.is_ws() {
                self.toggle_ws_connect(cx);
                return;
            }

            if tab.is_sending {
                return;
            }

            tab.is_sending = true;
            tab.response = None;
            tab.set_url(current_url);

            match tab.request {
                RequestItem::Http(ref mut r) => {
                    if matches!(r.method, veyak_models::HttpMethod::Get | veyak_models::HttpMethod::Head) {
                        r.body.raw = None;
                        r.body.mode = None;
                    } else if current_body.trim().is_empty() {
                        r.body.raw = None;
                    } else {
                        r.body.raw = Some(current_body);
                        if r.body.mode.is_none() {
                            r.body.mode = Some(veyak_models::BodyMode::Json);
                        }
                    }

                    let pre_s = self.pre_script_input.read(cx).value().to_string();
                    let post_s = self.post_script_input.read(cx).value().to_string();
                    r.pre_request_script = if pre_s.trim().is_empty() {
                        None
                    } else {
                        Some(pre_s)
                    };
                    r.post_request_script = if post_s.trim().is_empty() {
                        None
                    } else {
                        Some(post_s)
                    };
                }
                RequestItem::GraphQL(ref mut r) => {
                    let current_query = self.graphql_query_input.read(cx).value().to_string();
                    let current_vars = self.graphql_variables_input.read(cx).value().to_string();
                    r.query = current_query;
                    r.variables = current_vars;
                }
                RequestItem::Grpc(ref mut r) => {
                    let current_msg = self.grpc_message_input.read(cx).value().to_string();
                    r.message = current_msg;
                }
            }

            let dd = self.workspace.data_dir.clone();
            let app_state = self.workspace.app_state.clone();
            let req_item = tab.request.clone();

            cx.spawn(async move |this, cx| {
                let _bg_guard = tokio_runtime().enter();
                match req_item {
                    RequestItem::Http(req) => {
                        let result = tokio_runtime()
                            .spawn(async move { veyak_core::http::send_request(&dd, req).await })
                            .await
                            .unwrap_or_else(|e| Err(veyak_error::AppError::Http(e.to_string())));

                        if let Some(this) = this.upgrade() {
                            let _ = this.update(cx, |this, _| {
                                if let Some(tab) = this.tabs.active_tab_mut() {
                                    tab.is_sending = false;
                                    match result {
                                        Ok(res) => {
                                            // Dynamic Environment Variable Updates from Scripts
                                            if let Some(ref env_updates) = res.env_updates {
                                                if let Some(ref env_id) = this.workspace.active_environment_id.clone() {
                                                    for (k, v) in env_updates {
                                                        let _ = this.workspace.add_or_update_variable(env_id, k, v);
                                                    }
                                                }
                                            }

                                            // Auto-select Tests tab if tests ran and any failed
                                            if let Some(ref tests) = res.test_results {
                                                if tests.iter().any(|t| !t.passed) {
                                                    tab.active_response_subtab = ResponseSubtab::Tests;
                                                }
                                            }

                                            tab.response = Some(res);
                                        }
                                        Err(err) => {
                                            eprintln!("HTTP request failed: {err}");
                                            tab.response = Some(veyak_models::ApiResponse {
                                                status: 0,
                                                status_text: "Request Failed".into(),
                                                headers: std::collections::BTreeMap::new(),
                                                cookies: vec![],
                                                body: format!("Error dispatching request:\n\n{err}"),
                                                size_bytes: 0,
                                                time_ms: 0,
                                                console_output: None,
                                                test_results: None,
                                                env_updates: None,
                                            });
                                        }
                                    }
                                }
                            });
                        }
                    }
                    RequestItem::GraphQL(req) => {
                        let result = tokio_runtime()
                            .spawn(async move {
                                veyak_core::services::graphql::graphql_execute(&app_state, req).await
                            })
                            .await
                            .unwrap_or_else(|e| Err(veyak_error::AppError::GraphQlError(e.to_string())));

                        if let Some(this) = this.upgrade() {
                            let _ = this.update(cx, |this, _| {
                                if let Some(tab) = this.tabs.active_tab_mut() {
                                    tab.is_sending = false;
                                    match result {
                                        Ok(gql_res) => {
                                            let body = match (&gql_res.data, &gql_res.errors) {
                                                (Some(data), Some(errors)) => {
                                                    format!("{{\n  \"data\": {data},\n  \"errors\": {errors}\n}}")
                                                }
                                                (Some(data), None) => {
                                                    format!("{{\n  \"data\": {data}\n}}")
                                                }
                                                (None, Some(errors)) => {
                                                    format!("{{\n  \"errors\": {errors}\n}}")
                                                }
                                                (None, None) => "{}".to_string(),
                                            };
                                            tab.response = Some(veyak_models::ApiResponse {
                                                status: gql_res.status,
                                                status_text: gql_res.status_text,
                                                headers: gql_res.headers,
                                                cookies: vec![],
                                                body,
                                                size_bytes: gql_res.size_bytes,
                                                time_ms: gql_res.time_ms,
                                                console_output: None,
                                                test_results: None,
                                                env_updates: None,
                                            });
                                        }
                                        Err(err) => {
                                            eprintln!("GraphQL request failed: {err}");
                                            tab.response = Some(veyak_models::ApiResponse {
                                                status: 0,
                                                status_text: "GraphQL Failed".into(),
                                                headers: std::collections::BTreeMap::new(),
                                                cookies: vec![],
                                                body: format!(
                                                    "Error dispatching GraphQL request:\n\n{err}"
                                                ),
                                                size_bytes: 0,
                                                time_ms: 0,
                                                console_output: None,
                                                test_results: None,
                                                env_updates: None,
                                            });
                                        }
                                    }
                                }
                            });
                        }
                    }
                    RequestItem::Grpc(req) => {
                        let result = tokio_runtime()
                            .spawn(async move {
                                veyak_core::services::grpc::grpc_invoke(&app_state, req, None).await
                            })
                            .await
                            .unwrap_or_else(|e| Err(veyak_error::AppError::GrpcError(e.to_string())));

                        if let Some(this) = this.upgrade() {
                            let _ = this.update(cx, |this, _| {
                                if let Some(tab) = this.tabs.active_tab_mut() {
                                    tab.is_sending = false;
                                    match result {
                                        Ok(grpc_res) => {
                                            tab.response = Some(veyak_models::ApiResponse {
                                                status: grpc_res.status as u16,
                                                status_text: grpc_res.status_text,
                                                headers: grpc_res.metadata,
                                                cookies: vec![],
                                                body: grpc_res.message,
                                                size_bytes: grpc_res.size_bytes,
                                                time_ms: grpc_res.time_ms,
                                                console_output: None,
                                                test_results: None,
                                                env_updates: None,
                                            });
                                        }
                                        Err(err) => {
                                            eprintln!("gRPC request failed: {err}");
                                            tab.response = Some(veyak_models::ApiResponse {
                                                status: 0,
                                                status_text: "gRPC Failed".into(),
                                                headers: std::collections::BTreeMap::new(),
                                                cookies: vec![],
                                                body: format!(
                                                    "Error dispatching gRPC request:\n\n{err}"
                                                ),
                                                size_bytes: 0,
                                                time_ms: 0,
                                                console_output: None,
                                                test_results: None,
                                                env_updates: None,
                                            });
                                        }
                                    }
                                }
                            });
                        }
                    }
                }
            })
            .detach();
        }
    }

    pub fn reflect_grpc(&mut self, cx: &mut Context<Self>) {
        if self.is_grpc_reflecting {
            return;
        }

        let url = if let Some(tab) = self.tabs.active_tab() {
            let u = self.url_input.read(cx).value().to_string();
            if u.is_empty() {
                tab.url()
            } else {
                u
            }
        } else {
            return;
        };

        if url.trim().is_empty() {
            return;
        }

        self.is_grpc_reflecting = true;
        let app_state = self.workspace.app_state.clone();

        cx.spawn(async move |this, cx| {
            let _bg_guard = tokio_runtime().enter();
            let result = tokio_runtime()
                .spawn(async move {
                    veyak_core::services::grpc::grpc_reflect(&app_state, &url).await
                })
                .await
                .unwrap_or_else(|e| Err(veyak_error::AppError::GrpcError(e.to_string())));

            if let Some(this) = this.upgrade() {
                let _ = this.update(cx, |this, _| {
                    this.is_grpc_reflecting = false;
                    match result {
                        Ok(services) => {
                            this.grpc_services = services;
                            this.grpc_subtab = GrpcSubtab::Services;
                        }
                        Err(err) => {
                            eprintln!("gRPC reflection error: {err}");
                        }
                    }
                });
            }
        })
        .detach();
    }

    pub fn select_grpc_method(
        &mut self,
        service: String,
        method: String,
        method_type: GrpcMethodType,
    ) {
        if let Some(tab) = self.tabs.active_tab_mut() {
            if let RequestItem::Grpc(ref mut req) = tab.request {
                req.service = service;
                req.method = method;
                req.method_type = method_type;
            }
        }
        self.grpc_subtab = GrpcSubtab::Message;
    }

    pub fn introspect_graphql(&mut self, cx: &mut Context<Self>) {
        if self.is_graphql_introspecting {
            return;
        }

        let (url, headers, auth) = if let Some(tab) = self.tabs.active_tab() {
            let u = self.url_input.read(cx).value().to_string();
            let url = if u.is_empty() {
                tab.url()
            } else {
                u
            };
            match &tab.request {
                RequestItem::GraphQL(r) => (url, r.headers.clone(), Some(r.auth.clone())),
                _ => return,
            }
        } else {
            return;
        };

        if url.trim().is_empty() {
            return;
        }

        self.is_graphql_introspecting = true;
        let app_state = self.workspace.app_state.clone();

        cx.spawn(async move |this, cx| {
            let _bg_guard = tokio_runtime().enter();
            let result = tokio_runtime()
                .spawn(async move {
                    veyak_core::services::graphql::graphql_introspect(&app_state, &url, headers, auth)
                        .await
                })
                .await
                .unwrap_or_else(|e| Err(veyak_error::AppError::GraphQlError(e.to_string())));

            if let Some(this) = this.upgrade() {
                let _ = this.update(cx, |this, _| {
                    this.is_graphql_introspecting = false;
                    match result {
                        Ok(schema) => {
                            this.graphql_schema = Some(schema);
                            this.graphql_subtab = GraphQlSubtab::Schema;
                        }
                        Err(err) => {
                            eprintln!("GraphQL introspection error: {err}");
                        }
                    }
                });
            }
        })
        .detach();
    }

    pub fn toggle_ws_connect(&mut self, cx: &mut Context<Self>) {
        if self.is_ws_connected {
            if let Some(cid) = self.active_ws_connection_id.take() {
                let app_state = self.workspace.app_state.clone();
                tokio_runtime().spawn(async move {
                    let _ = veyak_core::ws::ws_disconnect(&app_state, &cid).await;
                });
            }
            self.is_ws_connected = false;
            self.ws_frames.push(WsFrameItem {
                id: uuid::Uuid::new_v4().to_string(),
                direction: WsFrameDirection::Incoming,
                timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
                payload: "Disconnected from WebSocket server".into(),
            });
            return;
        }

        let (url, headers) = if let Some(tab) = self.tabs.active_tab() {
            let u = self.url_input.read(cx).value().to_string();
            let url = if u.is_empty() {
                tab.url()
            } else {
                u
            };
            let headers = match &tab.request {
                RequestItem::Http(r) => r
                    .headers
                    .iter()
                    .filter(|h| h.enabled && !h.key.trim().is_empty())
                    .map(|h| (h.key.clone(), h.value.clone()))
                    .collect::<Vec<_>>(),
                _ => Vec::new(),
            };
            (url, headers)
        } else {
            return;
        };

        if url.trim().is_empty() {
            return;
        }

        let app_state = self.workspace.app_state.clone();
        let (event_tx, mut event_rx) = tokio::sync::mpsc::unbounded_channel::<veyak_models::WsEvent>();

        self.ws_frames.push(WsFrameItem {
            id: uuid::Uuid::new_v4().to_string(),
            direction: WsFrameDirection::Incoming,
            timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
            payload: format!("Connecting to {url}..."),
        });

        let connect_url = url.clone();
        cx.spawn(async move |this, cx| {
            let _bg_guard = tokio_runtime().enter();
            let connect_result = tokio_runtime()
                .spawn(async move {
                    veyak_core::ws::ws_connect(
                        &app_state,
                        connect_url,
                        headers,
                        event_tx,
                        None,
                    )
                    .await
                })
                .await
                .unwrap_or_else(|e| Err(veyak_error::AppError::WebSocket(e.to_string())));

            match connect_result {
                Ok(cid) => {
                    if let Some(this) = this.upgrade() {
                        let _ = this.update(cx, |this, _| {
                            this.is_ws_connected = true;
                            this.active_ws_connection_id = Some(cid.clone());
                            this.ws_frames.push(WsFrameItem {
                                id: uuid::Uuid::new_v4().to_string(),
                                direction: WsFrameDirection::Incoming,
                                timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
                                payload: format!("Connected (connection ID: {cid})"),
                            });
                        });
                    }

                    while let Some(event) = event_rx.recv().await {
                        if let Some(this) = this.upgrade() {
                            let _ = this.update(cx, |this, _| {
                                if event.direction == "closed" {
                                    this.is_ws_connected = false;
                                    this.active_ws_connection_id = None;
                                    this.ws_frames.push(WsFrameItem {
                                        id: uuid::Uuid::new_v4().to_string(),
                                        direction: WsFrameDirection::Incoming,
                                        timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
                                        payload: "WebSocket connection closed".into(),
                                    });
                                } else {
                                    let dir = if event.direction == "sent" {
                                        WsFrameDirection::Outgoing
                                    } else {
                                        WsFrameDirection::Incoming
                                    };
                                    let time = if let Ok(parsed) =
                                        chrono::DateTime::parse_from_rfc3339(&event.timestamp)
                                    {
                                        parsed.format("%H:%M:%S").to_string()
                                    } else {
                                        chrono::Local::now().format("%H:%M:%S").to_string()
                                    };
                                    this.ws_frames.push(WsFrameItem {
                                        id: uuid::Uuid::new_v4().to_string(),
                                        direction: dir,
                                        timestamp: time,
                                        payload: event.data.clone(),
                                    });
                                    if let Some(tab) = this.tabs.active_tab_mut() {
                                        tab.ws_messages.push(event);
                                    }
                                }
                            });
                        } else {
                            break;
                        }
                    }

                    if let Some(this) = this.upgrade() {
                        let _ = this.update(cx, |this, _| {
                            if this.is_ws_connected {
                                this.is_ws_connected = false;
                                this.active_ws_connection_id = None;
                                this.ws_frames.push(WsFrameItem {
                                    id: uuid::Uuid::new_v4().to_string(),
                                    direction: WsFrameDirection::Incoming,
                                    timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
                                    payload: "Connection closed".into(),
                                });
                            }
                        });
                    }
                }
                Err(err) => {
                    if let Some(this) = this.upgrade() {
                        let _ = this.update(cx, |this, _| {
                            this.is_ws_connected = false;
                            this.active_ws_connection_id = None;
                            this.ws_frames.push(WsFrameItem {
                                id: uuid::Uuid::new_v4().to_string(),
                                direction: WsFrameDirection::Incoming,
                                timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
                                payload: format!("Connection failed: {err}"),
                            });
                        });
                    }
                }
            }
        })
        .detach();
    }

    pub fn send_ws_message(&mut self, cx: &mut Context<Self>) {
        let msg = self.ws_message_input.read(cx).value().to_string();
        if msg.trim().is_empty() {
            return;
        }

        let cid = match &self.active_ws_connection_id {
            Some(id) => id.clone(),
            None => {
                self.ws_frames.push(WsFrameItem {
                    id: uuid::Uuid::new_v4().to_string(),
                    direction: WsFrameDirection::Incoming,
                    timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
                    payload: "Cannot send: WebSocket is not connected".into(),
                });
                return;
            }
        };

        let app_state = self.workspace.app_state.clone();
        let payload = msg.clone();

        cx.spawn(async move |this, cx| {
            let _bg_guard = tokio_runtime().enter();
            let result = tokio_runtime()
                .spawn(async move {
                    veyak_core::ws::ws_send(&app_state, &cid, &payload).await
                })
                .await
                .unwrap_or_else(|e| Err(veyak_error::AppError::WebSocket(e.to_string())));

            if let Some(this) = this.upgrade() {
                let _ = this.update(cx, |this, _| match result {
                    Ok(evt) => {
                        let time = if let Ok(parsed) =
                            chrono::DateTime::parse_from_rfc3339(&evt.timestamp)
                        {
                            parsed.format("%H:%M:%S").to_string()
                        } else {
                            chrono::Local::now().format("%H:%M:%S").to_string()
                        };
                        this.ws_frames.push(WsFrameItem {
                            id: uuid::Uuid::new_v4().to_string(),
                            direction: WsFrameDirection::Outgoing,
                            timestamp: time,
                            payload: evt.data.clone(),
                        });
                        if let Some(tab) = this.tabs.active_tab_mut() {
                            tab.ws_messages.push(evt);
                        }
                    }
                    Err(err) => {
                        this.ws_frames.push(WsFrameItem {
                            id: uuid::Uuid::new_v4().to_string(),
                            direction: WsFrameDirection::Incoming,
                            timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
                            payload: format!("Send failed: {err}"),
                        });
                    }
                });
            }
        })
        .detach();
    }

    pub fn create_request_in_collection(&mut self, collection_id: &str, folder_id: Option<&str>) {
        if let Ok(req) = self.workspace.create_request(collection_id, folder_id, "New Request") {
            self.tabs.open_request(req);
        }
    }

    pub fn create_folder_in_collection(&mut self, collection_id: &str) {
        let _ = self.workspace.create_folder(collection_id, None, "New Folder");
    }

    pub fn delete_collection(&mut self, collection_id: &str) {
        let _ = self.workspace.delete_collection(collection_id);
    }

    pub fn delete_folder(&mut self, folder_id: &str) {
        let _ = self.workspace.delete_folder(folder_id);
    }

    pub fn duplicate_request_by_id(&mut self, request_id: &str) {
        if let Ok(req) = self.workspace.duplicate_request(request_id) {
            self.tabs.open_request(req);
        }
    }

    pub fn delete_request_by_id(&mut self, request_id: &str) {
        self.tabs.close_tab(request_id);
        let _ = self.workspace.delete_request(request_id);
    }

    pub fn handle_palette_action(&mut self, action: PaletteAction, cx: &mut Context<Self>) {
        match action {
            PaletteAction::SendRequest => {
                self.send_active_request(cx);
            }
            PaletteAction::SaveRequest => {
                let current_url = self.url_input.read(cx).value().to_string();
                let current_body = self.body_input.read(cx).value().to_string();
                if let Some(tab) = self.tabs.active_tab_mut() {
                    tab.set_url(current_url);
                    if let RequestItem::Http(ref mut r) = tab.request {
                        if !current_body.is_empty() {
                            r.body.raw = Some(current_body);
                        }
                    }
                }
                let dd = self.workspace.data_dir.clone();
                let _ = self.tabs.save_active(&dd);
            }
            PaletteAction::CloseTab => {
                if let Some(id) = self.tabs.active_tab_id.clone() {
                    self.tabs.close_tab(&id);
                }
            }
            PaletteAction::NewRequest => {
                if let Some(col_id) = self.workspace.collection_trees.first().map(|c| c.collection.id.clone()) {
                    if let Ok(req) = self.workspace.create_request(&col_id, None, "New Request") {
                        self.tabs.open_request(req);
                    }
                }
            }
            PaletteAction::ToggleSidebar => {
                self.is_sidebar_open = !self.is_sidebar_open;
            }
            PaletteAction::OpenEnvironments => {
                self.is_env_modal_open = true;
            }
            PaletteAction::OpenSettings => {
                self.is_settings_modal_open = true;
            }
            PaletteAction::OpenCodeSnippet => {
                self.is_code_modal_open = true;
            }
            PaletteAction::OpenImportExport => {
                self.is_import_modal_open = true;
            }
        }
    }
}

impl Render for VeyakApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_inputs_for_active_tab(window, cx);

        let theme = self.theme;
        let ws_name = self
            .workspace
            .active_workspace
            .as_ref()
            .map(|w| w.name.clone())
            .unwrap_or_else(|| "Default Workspace".into());

        let env_name = self.workspace.environments.iter().find_map(|e| {
            if self.workspace.active_environment_id.as_deref() == Some(&e.environment.id) {
                Some(e.environment.name.clone())
            } else {
                None
            }
        });

        let is_maximized = window.is_maximized();

        let is_palette_open = self.is_command_palette_open;
        let active_tab_id = self.tabs.active_tab_id.clone();
        let entity = cx.entity().clone();

        let on_resp_subtab = {
            let entity = entity.clone();
            move |subtab: ResponseSubtab, _e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    this.select_response_subtab(subtab);
                });
            }
        };

        let on_copy_response_body = {
            let entity = entity.clone();
            move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, cx| {
                    if let Some(tab) = this.tabs.active_tab() {
                        if let Some(ref resp) = tab.response {
                            cx.write_to_clipboard(ClipboardItem::new_string(resp.body.clone()));
                        }
                    }
                });
            }
        };

        let on_select_palette_req = {
            let entity = entity.clone();
            move |req: RequestItem, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    this.tabs.open_request(req);
                    this.is_command_palette_open = false;
                });
            }
        };

        // Callbacks for request panel
        let on_select_subtab = {
            let entity = entity.clone();
            Rc::new(move |subtab: RequestSubtab, _e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    this.select_request_subtab(subtab);
                });
            })
        };

        let on_toggle_param = {
            let entity = entity.clone();
            Rc::new(move |idx: usize, _e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    if let Some(tab) = this.tabs.active_tab_mut() {
                        if let RequestItem::Http(ref mut r) = tab.request {
                            if let Some(p) = r.params.get_mut(idx) {
                                p.enabled = !p.enabled;
                                tab.is_dirty = true;
                            }
                        }
                    }
                });
            })
        };

        let on_delete_param = {
            let entity = entity.clone();
            Rc::new(move |idx: usize, _e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    if let Some(tab) = this.tabs.active_tab_mut() {
                        if let RequestItem::Http(ref mut r) = tab.request {
                            if idx < r.params.len() {
                                r.params.remove(idx);
                                tab.is_dirty = true;
                            }
                        }
                    }
                });
            })
        };

        let on_add_param = {
            let entity = entity.clone();
            Rc::new(move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    if let Some(tab) = this.tabs.active_tab_mut() {
                        if let RequestItem::Http(ref mut r) = tab.request {
                            r.params.push(veyak_models::KeyValueRow {
                                id: uuid::Uuid::new_v4().to_string(),
                                key: String::new(),
                                value: String::new(),
                                enabled: true,
                            });
                            tab.is_dirty = true;
                        }
                    }
                });
            })
        };

        let on_toggle_header = {
            let entity = entity.clone();
            Rc::new(move |idx: usize, _e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    if let Some(tab) = this.tabs.active_tab_mut() {
                        if let RequestItem::Http(ref mut r) = tab.request {
                            if let Some(h) = r.headers.get_mut(idx) {
                                h.enabled = !h.enabled;
                                tab.is_dirty = true;
                            }
                        }
                    }
                });
            })
        };

        let on_delete_header = {
            let entity = entity.clone();
            Rc::new(move |idx: usize, _e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    if let Some(tab) = this.tabs.active_tab_mut() {
                        if let RequestItem::Http(ref mut r) = tab.request {
                            if idx < r.headers.len() {
                                r.headers.remove(idx);
                                tab.is_dirty = true;
                            }
                        }
                    }
                });
            })
        };

        let on_add_header = {
            let entity = entity.clone();
            Rc::new(move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    if let Some(tab) = this.tabs.active_tab_mut() {
                        if let RequestItem::Http(ref mut r) = tab.request {
                            r.headers.push(veyak_models::KeyValueRow {
                                id: uuid::Uuid::new_v4().to_string(),
                                key: String::new(),
                                value: String::new(),
                                enabled: true,
                            });
                            tab.is_dirty = true;
                        }
                    }
                });
            })
        };

        let on_select_grpc_subtab = {
            let entity = entity.clone();
            Rc::new(move |subtab: GrpcSubtab, _e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    this.grpc_subtab = subtab;
                });
            })
        };

        let on_grpc_reflect = {
            let entity = entity.clone();
            Rc::new(move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, cx| {
                    this.reflect_grpc(cx);
                });
            })
        };

        let on_select_grpc_method = {
            let entity = entity.clone();
            Rc::new(
                move |svc: String,
                      mth: String,
                      mth_type: GrpcMethodType,
                      _e: &MouseDownEvent,
                      _w: &mut Window,
                      cx: &mut App| {
                    entity.update(cx, |this, _| {
                        this.select_grpc_method(svc, mth, mth_type);
                    });
                },
            )
        };

        let on_select_graphql_subtab = {
            let entity = entity.clone();
            Rc::new(move |subtab: GraphQlSubtab, _e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    this.graphql_subtab = subtab;
                });
            })
        };

        let on_graphql_introspect = {
            let entity = entity.clone();
            Rc::new(move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, cx| {
                    this.introspect_graphql(cx);
                });
            })
        };

        let on_ws_toggle_connect = {
            let entity = entity.clone();
            Rc::new(move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, cx| {
                    this.toggle_ws_connect(cx);
                });
            })
        };

        let on_ws_send_message = {
            let entity = entity.clone();
            Rc::new(move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, cx| {
                    this.send_ws_message(cx);
                });
            })
        };

        let on_select_script_hook = {
            let entity = entity.clone();
            Rc::new(move |subtab: ScriptHookTab, _e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    this.script_hook_tab = subtab;
                });
            })
        };

        let req_callbacks = RequestPanelCallbacks {
            on_select_subtab,
            on_select_script_hook,
            on_toggle_param,
            on_delete_param,
            on_add_param,
            on_toggle_header,
            on_delete_header,
            on_add_header,
            on_select_grpc_subtab,
            on_grpc_reflect,
            on_select_grpc_method,
            on_select_graphql_subtab,
            on_graphql_introspect,
            on_ws_toggle_connect,
            on_ws_send_message,
        };

        // Environment modal callbacks
        let on_select_env = {
            let entity = entity.clone();
            Rc::new(move |env_id: String, _e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    let _ = this.workspace.set_active_environment(Some(&env_id));
                });
            })
        };

        let on_add_env = {
            let entity = entity.clone();
            Rc::new(move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    let _ = this.workspace.create_environment("New Environment");
                });
            })
        };

        let on_add_var = {
            let entity = entity.clone();
            Rc::new(move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    if let Some(env_id) = this.workspace.active_environment_id.clone() {
                        let _ = this.workspace.add_or_update_variable(&env_id, "KEY", "VALUE");
                    }
                });
            })
        };

        let on_toggle_var = {
            Rc::new(move |_idx: usize, _e: &MouseDownEvent, _w: &mut Window, _cx: &mut App| {})
        };

        let on_delete_var = {
            Rc::new(move |_idx: usize, _e: &MouseDownEvent, _w: &mut Window, _cx: &mut App| {})
        };

        let on_close_env = {
            let entity = entity.clone();
            Rc::new(move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                entity.update(cx, |this, _| {
                    this.is_env_modal_open = false;
                });
            })
        };

        div()
            .track_focus(&self.focus_handle)
            .key_context("Root")
            .on_action(cx.listener(|this, _: &SendRequest, _, cx| {
                this.send_active_request(cx);
            }))
            .on_action(cx.listener(|this, _: &SaveRequest, _, cx| {
                let current_url = this.url_input.read(cx).value().to_string();
                let current_body = this.body_input.read(cx).value().to_string();
                if let Some(tab) = this.tabs.active_tab_mut() {
                    tab.set_url(current_url);
                    if let RequestItem::Http(ref mut r) = tab.request {
                        if !current_body.is_empty() {
                            r.body.raw = Some(current_body);
                        }
                    }
                }
                let dd = this.workspace.data_dir.clone();
                let _ = this.tabs.save_active(&dd);
            }))
            .on_action(cx.listener(|this, _: &CloseTab, _, _| {
                if let Some(id) = this.tabs.active_tab_id.clone() {
                    this.tabs.close_tab(&id);
                }
            }))
            .on_action(cx.listener(|this, _: &NewRequest, _, _| {
                if let Some(col_id) = this.workspace.collection_trees.first().map(|c| c.collection.id.clone()) {
                    if let Ok(req) = this.workspace.create_request(&col_id, None, "New Request") {
                        this.tabs.open_request(req);
                    }
                }
            }))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, _| {
                this.is_sidebar_open = !this.is_sidebar_open;
            }))
            .on_action(cx.listener(|this, _: &ToggleCommandPalette, _, _| {
                this.is_command_palette_open = !this.is_command_palette_open;
            }))
            .on_action(cx.listener(|this, _: &OpenCodeModal, window, cx| {
                this.is_code_modal_open = !this.is_code_modal_open;
                if this.is_code_modal_open {
                    this.update_code_snippet(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &OpenImportModal, window, cx| {
                this.is_import_modal_open = !this.is_import_modal_open;
                if this.is_import_modal_open {
                    this.update_export_preview(window, cx);
                }
            }))
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.bg)
            .text_color(theme.text_primary)
            // Title Bar
            .child(render_titlebar(
                &theme,
                ws_name.clone(),
                env_name,
                is_maximized,
                cx.listener(|this, _, _, _| {
                    this.is_sidebar_open = !this.is_sidebar_open;
                }),
                cx.listener(|this, _, _, _| {
                    this.is_workspace_modal_open = !this.is_workspace_modal_open;
                }),
                cx.listener(|this, _, _, _| {
                    this.is_command_palette_open = !this.is_command_palette_open;
                }),
                cx.listener(|this, _, window, cx| {
                    this.is_code_modal_open = !this.is_code_modal_open;
                    if this.is_code_modal_open {
                        this.update_code_snippet(window, cx);
                    }
                }),
                cx.listener(|this, _, window, cx| {
                    this.is_import_modal_open = !this.is_import_modal_open;
                    if this.is_import_modal_open {
                        this.update_export_preview(window, cx);
                    }
                }),
                cx.listener(|this, _, _, _| {
                    this.is_env_modal_open = !this.is_env_modal_open;
                }),
                cx.listener(|this, _, _, _| {
                    this.is_settings_modal_open = !this.is_settings_modal_open;
                }),
            ))
            // Workspace Body
            .child(
                div()
                    .flex()
                    .flex_1()
                    .overflow_hidden()
                    // 1. Sidebar (Collections Tree) - Collapsible via ⌘B
                    .when(self.is_sidebar_open, |d| {
                        d.child(
                            div()
                                .w(px(250.0))
                                .flex()
                                .flex_col()
                                .bg(theme.panel)
                                .border_r_1()
                                .border_color(theme.border_muted)
                                // Workspace Selector Row
                                .child(render_workspace_selector(
                                    &theme,
                                    &ws_name,
                                    cx.listener(|this, _, _, _| {
                                        this.is_workspace_modal_open = true;
                                    }),
                                ))
                                // Sidebar Header
                                .child(render_sidebar_header(
                                    &theme,
                                    cx.listener(|this, _, _, _| {
                                        let _ = this.workspace.create_collection("New Collection");
                                    }),
                                ))
                                // Sidebar Tree Content
                                .child(
                                    div()
                                        .flex_1()
                                        .overflow_y_scrollbar()
                                        .p_2()
                                        .children(self.workspace.collection_trees.iter().map(|tree| {
                                            let col_id = tree.collection.id.clone();
                                            let col_id_add = col_id.clone();
                                            let col_id_fld = col_id.clone();
                                            let col_id_del = col_id.clone();
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap_1()
                                                // Collection Header Row
                                                .child(render_collection_row(
                                                    &theme,
                                                    &tree.collection.name,
                                                    cx.listener(move |this, _, _, _| {
                                                        this.create_request_in_collection(&col_id_add, None);
                                                    }),
                                                    cx.listener(move |this, _, _, _| {
                                                        this.create_folder_in_collection(&col_id_fld);
                                                    }),
                                                    cx.listener(move |this, _, _, _| {
                                                        this.delete_collection(&col_id_del);
                                                    }),
                                                ))
                                                // Root Requests
                                                .children(tree.requests.iter().map(|req| {
                                                    let is_active =
                                                        active_tab_id.as_deref() == Some(&req.id());
                                                    let req_id = req.id().to_string();
                                                    let req_id_dup = req_id.clone();
                                                    let req_id_del = req_id.clone();
                                                    render_request_row(
                                                        &theme,
                                                        req,
                                                        is_active,
                                                        16.0,
                                                        cx.listener(move |this, _, _, _| {
                                                            this.open_request_by_id(&req_id);
                                                        }),
                                                        cx.listener(move |this, _, _, _| {
                                                            this.duplicate_request_by_id(&req_id_dup);
                                                        }),
                                                        cx.listener(move |this, _, _, _| {
                                                            this.delete_request_by_id(&req_id_del);
                                                        }),
                                                    )
                                                }))
                                                // Folders
                                                .children(tree.folders.iter().map(|folder| {
                                                    let fld_id = folder.folder.id.clone();
                                                    let fld_col_id = folder.folder.collection_id.clone();
                                                    let fld_id_req = fld_id.clone();
                                                    let fld_id_del = fld_id.clone();
                                                    div()
                                                        .flex()
                                                        .flex_col()
                                                        .gap_0p5()
                                                        .child(render_folder_row(
                                                            &theme,
                                                            &folder.folder.name,
                                                            16.0,
                                                            cx.listener(move |this, _, _, _| {
                                                                this.create_request_in_collection(&fld_col_id, Some(&fld_id_req));
                                                            }),
                                                            cx.listener(move |this, _, _, _| {
                                                                this.delete_folder(&fld_id_del);
                                                            }),
                                                        ))
                                                        .children(folder.requests.iter().map(|req| {
                                                            let is_active = active_tab_id.as_deref()
                                                                == Some(&req.id());
                                                            let req_id = req.id().to_string();
                                                            let req_id_dup = req_id.clone();
                                                            let req_id_del = req_id.clone();
                                                            render_request_row(
                                                                &theme,
                                                                req,
                                                                is_active,
                                                                32.0,
                                                                cx.listener(move |this, _, _, _| {
                                                                    this.open_request_by_id(&req_id);
                                                                }),
                                                                cx.listener(move |this, _, _, _| {
                                                                    this.duplicate_request_by_id(&req_id_dup);
                                                                }),
                                                                cx.listener(move |this, _, _, _| {
                                                                    this.delete_request_by_id(&req_id_del);
                                                                }),
                                                            )
                                                        }))
                                                }))
                                        })),
                                ),
                        )
                    })
                    // 2. Editor & Panes Area
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .overflow_hidden()
                            // Tab Strip
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .h(px(34.0))
                                    .bg(theme.panel)
                                    .border_b_1()
                                    .border_color(theme.border_muted)
                                    .children(self.tabs.tabs.iter().map(|tab| {
                                        let tab_id = tab.id.clone();
                                        let is_active = active_tab_id.as_deref() == Some(&tab_id);
                                        let id_select = tab_id.clone();
                                        let id_close = tab_id.clone();

                                        render_tab(
                                            &theme,
                                            tab,
                                            is_active,
                                            cx.listener(move |this, _, _, _| {
                                                this.tabs.set_active_tab(&id_select);
                                            }),
                                            cx.listener(move |this, _, _, _| {
                                                this.tabs.close_tab(&id_close);
                                            }),
                                        )
                                    }))
                                    .child(render_tab_strip_header(
                                        &theme,
                                        cx.listener(|this, _, _, _| {
                                            if let Some(col_id) = this.workspace.collection_trees.first().map(|c| c.collection.id.clone()) {
                                                if let Ok(req) = this.workspace.create_request(
                                                    &col_id,
                                                    None,
                                                    "New Request",
                                                ) {
                                                    this.tabs.open_request(req);
                                                }
                                            }
                                        }),
                                    )),
                            )
                            // Content Area (Address bar + Split Request/Response panes)
                            .child(
                                div()
                                    .flex_1()
                                    .overflow_hidden()
                                    .child(if let Some(active_tab) = self.tabs.active_tab() {
                                        let req_props = RequestPanelProps {
                                            theme: &theme,
                                            tab: active_tab,
                                            body_input: &self.body_input,
                                            grpc_message_input: &self.grpc_message_input,
                                            graphql_query_input: &self.graphql_query_input,
                                            graphql_variables_input: &self.graphql_variables_input,
                                            ws_message_input: &self.ws_message_input,
                                            pre_script_input: &self.pre_script_input,
                                            post_script_input: &self.post_script_input,
                                            script_hook_tab: self.script_hook_tab,
                                            is_ws_connected: self.is_ws_connected,
                                            ws_frames: &self.ws_frames,
                                            grpc_subtab: self.grpc_subtab,
                                            graphql_subtab: self.graphql_subtab,
                                            grpc_services: &self.grpc_services,
                                            is_grpc_reflecting: self.is_grpc_reflecting,
                                            graphql_schema: self.graphql_schema.as_ref(),
                                            is_graphql_introspecting: self.is_graphql_introspecting,
                                        };

                                        div()
                                            .flex()
                                            .flex_col()
                                            .size_full()
                                            // Address Bar
                                            .child(render_address_bar(
                                                &theme,
                                                active_tab,
                                                &self.url_input,
                                                self.is_ws_connected,
                                                cx.listener(|this, _, _, cx| {
                                                    this.send_active_request(cx);
                                                }),
                                                cx.listener(|this, _, _, cx| {
                                                    let current_url = this.url_input.read(cx).value().to_string();
                                                    let current_body = this.body_input.read(cx).value().to_string();
                                                    if let Some(tab) = this.tabs.active_tab_mut() {
                                                        tab.set_url(current_url);
                                                        if let RequestItem::Http(ref mut r) = tab.request {
                                                            if !current_body.is_empty() {
                                                                r.body.raw = Some(current_body);
                                                            }
                                                        }
                                                    }
                                                    let dd = this.workspace.data_dir.clone();
                                                    let _ = this.tabs.save_active(&dd);
                                                }),
                                            ))
                                            // Content Area: Full-width for WebSocket, Split Panes for HTTP/gRPC/GraphQL
                                            .child(if active_tab.is_ws() {
                                                // WebSocket full-width streaming studio
                                                div()
                                                    .flex_1()
                                                    .size_full()
                                                    .overflow_hidden()
                                                    .child(render_request_panel(
                                                        req_props,
                                                        req_callbacks,
                                                    ))
                                            } else {
                                                // Split Panes: Request Panel (left) + Response Panel (right)
                                                div()
                                                    .flex()
                                                    .flex_1()
                                                    .overflow_hidden()
                                                    // Request Panel
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .overflow_hidden()
                                                            .child(render_request_panel(
                                                                req_props,
                                                                req_callbacks,
                                                            )),
                                                    )
                                                    // Response Panel
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .overflow_hidden()
                                                            .child(render_response_panel(
                                                                &theme,
                                                                active_tab,
                                                                on_resp_subtab,
                                                                on_copy_response_body,
                                                            )),
                                                    )
                                            })
                                            .into_any_element()
                                    } else {
                                        // Empty Workspace state
                                        div()
                                            .flex()
                                            .flex_col()
                                            .size_full()
                                            .items_center()
                                            .justify_center()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .text_size(px(32.0))
                                                    .child("⚡"),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(14.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(theme.text_secondary)
                                                    .child("No Open Tabs"),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(12.0))
                                                    .text_color(theme.text_muted)
                                                    .child("Select a request from the sidebar or press ⌘K to search"),
                                            )
                                            .into_any_element()
                                    }),
                            ),
                    ),
            )
            // Command Palette Modal Overlay
            .when(is_palette_open, |d| {
                let mut all_requests = Vec::new();
                for tree in &self.workspace.collection_trees {
                    for req in &tree.requests {
                        all_requests.push(req.clone());
                    }
                    for folder in &tree.folders {
                        for req in &folder.requests {
                            all_requests.push(req.clone());
                        }
                    }
                }
                let palette_query = self.palette_input.read(cx).value().to_string();
                let on_select_palette_action = {
                    let entity = entity.clone();
                    move |action: PaletteAction, _w: &mut Window, cx: &mut App| {
                        entity.update(cx, |this, cx| {
                            this.is_command_palette_open = false;
                            this.handle_palette_action(action, cx);
                        });
                    }
                };
                d.child(render_command_palette(
                    &theme,
                    &self.palette_input,
                    &palette_query,
                    &all_requests,
                    on_select_palette_action,
                    on_select_palette_req,
                    cx.listener(|this, _, _, _| {
                        this.is_command_palette_open = false;
                    }),
                ))
            })
            // Environment Modal Overlay
            .when(self.is_env_modal_open, |d| {
                let envs: Vec<veyak_models::Environment> = self
                    .workspace
                    .environments
                    .iter()
                    .map(|e| e.environment.clone())
                    .collect();
                let active_env_id = self.workspace.active_environment_id.as_deref();
                let active_vars = self
                    .workspace
                    .environments
                    .iter()
                    .find(|e| Some(e.environment.id.as_str()) == active_env_id)
                    .map(|e| e.variables.clone())
                    .unwrap_or_default();

                d.child(render_environment_modal(
                    &theme,
                    &envs,
                    active_env_id,
                    &active_vars,
                    on_select_env,
                    on_add_env,
                    on_add_var,
                    on_toggle_var,
                    on_delete_var,
                    on_close_env,
                ))
            })
            // Settings Modal Overlay
            .when(self.is_settings_modal_open, |d| {
                d.child(render_settings_modal(
                    &theme,
                    13.0,
                    30,
                    cx.listener(|this, _, _, _| {
                        this.is_settings_modal_open = false;
                    }),
                ))
            })
            // Code Snippet Modal Overlay
            .when(self.is_code_modal_open, |d| {
                let on_select_lang = {
                    let entity = entity.clone();
                    Rc::new(move |lang: SnippetLang, _e: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                        entity.update(cx, |this, cx| {
                            this.selected_snippet_lang = lang;
                            this.update_code_snippet(window, cx);
                        });
                    })
                };
                let on_copy = {
                    let entity = entity.clone();
                    Rc::new(move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                        entity.update(cx, |this, cx| {
                            let code = this.snippet_input.read(cx).value().to_string();
                            cx.write_to_clipboard(ClipboardItem::new_string(code));
                        });
                    })
                };
                let on_close_code = {
                    let entity = entity.clone();
                    Rc::new(move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                        entity.update(cx, |this, _| {
                            this.is_code_modal_open = false;
                        });
                    })
                };
                d.child(render_code_snippet_modal(
                    &theme,
                    self.selected_snippet_lang,
                    &self.snippet_input,
                    on_select_lang,
                    on_copy,
                    on_close_code,
                ))
            })
            // Import / Export Modal Overlay
            .when(self.is_import_modal_open, |d| {
                let on_select_tab = {
                    let entity = entity.clone();
                    Rc::new(move |tab: ImportExportTab, _e: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                        entity.update(cx, |this, cx| {
                            this.import_export_tab = tab;
                            if tab == ImportExportTab::Export {
                                this.update_export_preview(window, cx);
                            }
                        });
                    })
                };
                let on_execute_import = {
                    let entity = entity.clone();
                    Rc::new(move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                        entity.update(cx, |this, cx| {
                            let content = this.import_input.read(cx).value().to_string();
                            if let Some(ref ws) = this.workspace.active_workspace {
                                if let Ok(_summary) = veyak_core::services::import_export::import_data(
                                    &this.workspace.data_dir,
                                    &ws.id,
                                    None,
                                    &content,
                                    None,
                                ) {
                                    let _ = this.workspace.reload_collections_and_environments();
                                    this.is_import_modal_open = false;
                                }
                            }
                        });
                    })
                };
                let on_copy_export = {
                    let entity = entity.clone();
                    Rc::new(move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                        entity.update(cx, |this, cx| {
                            let json = this.export_preview_input.read(cx).value().to_string();
                            cx.write_to_clipboard(ClipboardItem::new_string(json));
                        });
                    })
                };
                let on_close_import = {
                    let entity = entity.clone();
                    Rc::new(move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                        entity.update(cx, |this, _| {
                            this.is_import_modal_open = false;
                        });
                    })
                };
                d.child(render_import_export_modal(
                    &theme,
                    self.import_export_tab,
                    &self.import_input,
                    &self.export_preview_input,
                    None,
                    on_select_tab,
                    on_execute_import,
                    on_copy_export,
                    on_close_import,
                ))
            })
            // Workspace Modal Overlay
            .when(self.is_workspace_modal_open, |d| {
                let on_select = {
                    let entity = entity.clone();
                    Rc::new(move |ws_id: String, _e: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                        entity.update(cx, |this, cx| {
                            this.switch_workspace(&ws_id, window, cx);
                        });
                    })
                };
                let on_create = {
                    let entity = entity.clone();
                    Rc::new(move |_e: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                        entity.update(cx, |this, cx| {
                            let name = this.new_workspace_input.read(cx).value().trim().to_string();
                            if !name.is_empty() {
                                if let Ok(new_ws) = this.workspace.create_workspace(&name) {
                                    this.new_workspace_input.update(cx, |state, cx| {
                                        state.set_value("", window, cx);
                                    });
                                    this.switch_workspace(&new_ws.id, window, cx);
                                }
                            }
                        });
                    })
                };
                let on_close = {
                    let entity = entity.clone();
                    Rc::new(move |_e: &MouseDownEvent, _w: &mut Window, cx: &mut App| {
                        entity.update(cx, |this, _| {
                            this.is_workspace_modal_open = false;
                        });
                    })
                };
                d.child(render_workspace_modal(
                    &theme,
                    &self.workspace.workspaces,
                    self.workspace.active_workspace.as_ref().map(|w| w.id.as_str()),
                    &self.new_workspace_input,
                    on_select,
                    on_create,
                    on_close,
                ))
            })
    }
}

fn main() {
    let rt = tokio_runtime();
    let _tokio_guard = rt.enter();

    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);

        cx.bind_keys([
            KeyBinding::new("ctrl-enter", SendRequest, None),
            KeyBinding::new("cmd-enter", SendRequest, None),
            KeyBinding::new("ctrl-s", SaveRequest, None),
            KeyBinding::new("cmd-s", SaveRequest, None),
            KeyBinding::new("ctrl-w", CloseTab, None),
            KeyBinding::new("cmd-w", CloseTab, None),
            KeyBinding::new("ctrl-t", NewRequest, None),
            KeyBinding::new("cmd-t", NewRequest, None),
            KeyBinding::new("ctrl-b", ToggleSidebar, None),
            KeyBinding::new("cmd-b", ToggleSidebar, None),
            KeyBinding::new("ctrl-k", ToggleCommandPalette, None),
            KeyBinding::new("cmd-k", ToggleCommandPalette, None),
            KeyBinding::new("ctrl-p", ToggleCommandPalette, None),
            KeyBinding::new("cmd-p", ToggleCommandPalette, None),
            KeyBinding::new("ctrl-shift-c", OpenCodeModal, None),
            KeyBinding::new("cmd-shift-c", OpenCodeModal, None),
            KeyBinding::new("ctrl-i", OpenImportModal, None),
            KeyBinding::new("cmd-i", OpenImportModal, None),
        ]);

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1280.0), px(840.0)),
                cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some("Veyak Studio".into()),
                appears_transparent: true,
                traffic_light_position: Some(gpui_kit::point(px(12.0), px(12.0))),
                ..Default::default()
            }),
            ..Default::default()
        };

        gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| VeyakApp::new(window, cx)))
            .expect("failed to open Veyak GPUI window");
    });
}
