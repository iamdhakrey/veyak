use veyak_core::services::collections;
use veyak_db::DataDir;
use veyak_error::AppResult;
use veyak_models::{
    ApiResponse, HttpMethod, RequestItem, WsEvent,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RequestSubtab {
    Params,
    Headers,
    Auth,
    Body,
    Scripts,
    Cookies,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResponseSubtab {
    Body,
    Headers,
    Cookies,
    Tests,
    Console,
    Timeline,
    History,
}

#[derive(Clone, Debug)]
pub struct RequestTab {
    pub id: String,
    pub request: RequestItem,
    pub is_dirty: bool,
    pub is_sending: bool,
    pub response: Option<ApiResponse>,
    pub error: Option<String>,
    pub active_subtab: RequestSubtab,
    pub active_response_subtab: ResponseSubtab,
    pub ws_messages: Vec<WsEvent>,
    pub ws_status: String,
}

impl RequestTab {
    pub fn new(request: RequestItem) -> Self {
        Self {
            id: request.id().to_string(),
            request,
            is_dirty: false,
            is_sending: false,
            response: None,
            error: None,
            active_subtab: RequestSubtab::Params,
            active_response_subtab: ResponseSubtab::Body,
            ws_messages: Vec::new(),
            ws_status: "disconnected".into(),
        }
    }

    pub fn name(&self) -> &str {
        match &self.request {
            RequestItem::Http(r) => &r.name,
            RequestItem::Grpc(r) => &r.name,
            RequestItem::GraphQL(r) => &r.name,
        }
    }

    pub fn is_ws(&self) -> bool {
        matches!(&self.request, RequestItem::Http(r) if matches!(r.method, HttpMethod::Ws))
    }

    pub fn method_label(&self) -> String {
        match &self.request {
            RequestItem::Http(r) => {
                if matches!(r.method, HttpMethod::Ws) {
                    "WS".into()
                } else {
                    r.method.as_str().to_uppercase()
                }
            }
            RequestItem::Grpc(_) => "gRPC".into(),
            RequestItem::GraphQL(_) => "GQL".into(),
        }
    }

    pub fn url(&self) -> String {
        match &self.request {
            RequestItem::Http(r) => r.url.clone(),
            RequestItem::Grpc(r) => r.url.clone(),
            RequestItem::GraphQL(r) => r.url.clone(),
        }
    }

    pub fn set_url(&mut self, new_url: String) {
        match &mut self.request {
            RequestItem::Http(r) => r.url = new_url,
            RequestItem::Grpc(r) => r.url = new_url,
            RequestItem::GraphQL(r) => r.url = new_url,
        }
        self.is_dirty = true;
    }
}

#[derive(Clone, Default)]
pub struct TabsState {
    pub tabs: Vec<RequestTab>,
    pub active_tab_id: Option<String>,
}

impl TabsState {
    pub fn open_request(&mut self, request: RequestItem) {
        let req_id = request.id().to_string();
        if let Some(_) = self.tabs.iter().position(|t| t.id == req_id) {
            self.active_tab_id = Some(req_id);
        } else {
            let tab = RequestTab::new(request);
            self.tabs.push(tab);
            self.active_tab_id = Some(req_id);
        }
    }

    pub fn close_tab(&mut self, tab_id: &str) {
        if let Some(pos) = self.tabs.iter().position(|t| t.id == tab_id) {
            self.tabs.remove(pos);
            if self.active_tab_id.as_deref() == Some(tab_id) {
                if self.tabs.is_empty() {
                    self.active_tab_id = None;
                } else if pos >= self.tabs.len() {
                    self.active_tab_id = Some(self.tabs[pos - 1].id.clone());
                } else {
                    self.active_tab_id = Some(self.tabs[pos].id.clone());
                }
            }
        }
    }

    pub fn set_active_tab(&mut self, tab_id: &str) {
        if self.tabs.iter().any(|t| t.id == tab_id) {
            self.active_tab_id = Some(tab_id.to_string());
        }
    }

    pub fn active_tab(&self) -> Option<&RequestTab> {
        let id = self.active_tab_id.as_ref()?;
        self.tabs.iter().find(|t| &t.id == id)
    }

    pub fn active_tab_mut(&mut self) -> Option<&mut RequestTab> {
        let id = self.active_tab_id.clone()?;
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    pub fn save_active(&mut self, dd: &DataDir) -> AppResult<()> {
        if let Some(tab) = self.active_tab_mut() {
            collections::save_request(dd, &tab.request)?;
            tab.is_dirty = false;
        }
        Ok(())
    }
}
