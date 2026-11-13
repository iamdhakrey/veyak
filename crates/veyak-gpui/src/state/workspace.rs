use std::path::PathBuf;
use std::sync::Arc;
use veyak_core::services::{collections, environments, workspaces};
use veyak_core::state::AppState;
use veyak_db::DataDir;
use veyak_error::AppResult;
use veyak_models::{
    Collection, CollectionTree, EnvironmentWithVariables, Folder,
    RequestItem, Workspace,
};

#[derive(Clone)]
pub struct WorkspaceState {
    pub app_state: Arc<AppState>,
    pub data_dir: DataDir,
    pub workspaces: Vec<Workspace>,
    pub active_workspace: Option<Workspace>,
    pub collection_trees: Vec<CollectionTree>,
    pub environments: Vec<EnvironmentWithVariables>,
    pub active_environment_id: Option<String>,
}

pub fn resolve_app_data_dir() -> PathBuf {
    if let Ok(override_dir) = std::env::var("VEYAK_DATA_DIR") {
        return PathBuf::from(override_dir);
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("com.iamdhakrey.veyak");
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("com.iamdhakrey.veyak");
        }
    }

    // Linux / Unix fallback
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        PathBuf::from(xdg).join("com.iamdhakrey.veyak")
    } else {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        PathBuf::from(home).join(".local/share/com.iamdhakrey.veyak")
    }
}

impl WorkspaceState {
    pub fn init() -> AppResult<Self> {
        let app_dir = resolve_app_data_dir();
        std::fs::create_dir_all(&app_dir)?;
        let data_dir = veyak_db::init_data_dir(&app_dir)?;
        let app_state = Arc::new(AppState::new(data_dir.clone()));

        eprintln!("[veyak-gpui] Initialized data directory: {:?}", data_dir.root());

        let mut state = Self {
            app_state,
            data_dir,
            workspaces: Vec::new(),
            active_workspace: None,
            collection_trees: Vec::new(),
            environments: Vec::new(),
            active_environment_id: None,
        };

        state.reload_all()?;
        Ok(state)
    }

    pub fn reload_all(&mut self) -> AppResult<()> {
        let ws_list = workspaces::list_workspaces(&self.data_dir)?;
        eprintln!("[veyak-gpui] Discovered {} workspace(s):", ws_list.len());
        for ws in &ws_list {
            let col_count = collections::get_collection_trees(&self.data_dir, &ws.id)
                .map(|c| c.len())
                .unwrap_or(0);
            eprintln!("  • [{}] \"{}\" ({} collections)", ws.id, ws.name, col_count);
        }
        self.workspaces = ws_list;

        let active_state = workspaces::get_active_state_full(&self.data_dir)?;
        self.active_environment_id = active_state.active_environment_id;

        if let Some(ws_id) = &active_state.active_workspace_id {
            self.active_workspace = self.workspaces.iter().find(|w| &w.id == ws_id).cloned();
        }

        // Check if currently selected workspace has collections
        let active_has_cols = self
            .active_workspace
            .as_ref()
            .and_then(|w| collections::get_collection_trees(&self.data_dir, &w.id).ok())
            .map(|c| !c.is_empty())
            .unwrap_or(false);

        // If active workspace is None or is empty while another workspace HAS collections:
        if !active_has_cols {
            if let Some(ws_with_cols) = self.workspaces.iter().find(|w| {
                collections::get_collection_trees(&self.data_dir, &w.id)
                    .map(|c| !c.is_empty())
                    .unwrap_or(false)
            }) {
                eprintln!(
                    "[veyak-gpui] Auto-activating workspace with collections: [{}] \"{}\"",
                    ws_with_cols.id, ws_with_cols.name
                );
                self.active_workspace = Some(ws_with_cols.clone());
                let _ = workspaces::set_active_workspace(&self.data_dir, &ws_with_cols.id);
            } else if self.active_workspace.is_none() {
                if let Some(first) = self.workspaces.first() {
                    self.active_workspace = Some(first.clone());
                    let _ = workspaces::set_active_workspace(&self.data_dir, &first.id);
                }
            }
        }

        eprintln!(
            "[veyak-gpui] Active workspace: {:?}",
            self.active_workspace.as_ref().map(|w| (&w.id, &w.name))
        );

        self.reload_collections_and_environments()?;
        eprintln!(
            "[veyak-gpui] Loaded {} collection tree(s)",
            self.collection_trees.len()
        );
        Ok(())
    }

    pub fn reload_collections_and_environments(&mut self) -> AppResult<()> {
        if let Some(active_ws) = &self.active_workspace {
            self.collection_trees = collections::get_collection_trees(&self.data_dir, &active_ws.id)?;
            self.environments = environments::list_environments(
                &self.data_dir,
                Some(&active_ws.id),
                None,
            )?;
        } else {
            self.collection_trees.clear();
            self.environments.clear();
        }
        Ok(())
    }

    pub fn set_active_workspace(&mut self, ws_id: &str) -> AppResult<()> {
        workspaces::set_active_workspace(&self.data_dir, ws_id)?;
        self.active_workspace = self.workspaces.iter().find(|w| w.id == ws_id).cloned();
        self.reload_collections_and_environments()?;
        Ok(())
    }

    pub fn create_workspace(&mut self, name: &str) -> AppResult<Workspace> {
        let ws = workspaces::create_workspace(&self.data_dir, name)?;
        self.workspaces.push(ws.clone());
        self.set_active_workspace(&ws.id)?;
        Ok(ws)
    }

    pub fn rename_workspace(&mut self, ws_id: &str, new_name: &str) -> AppResult<()> {
        workspaces::rename_workspace(&self.data_dir, ws_id, new_name)?;
        if let Some(ws) = self.workspaces.iter_mut().find(|w| w.id == ws_id) {
            ws.name = new_name.to_string();
        }
        if let Some(ref mut active) = self.active_workspace {
            if active.id == ws_id {
                active.name = new_name.to_string();
            }
        }
        Ok(())
    }

    pub fn delete_workspace(&mut self, ws_id: &str) -> AppResult<()> {
        workspaces::delete_workspace(&self.data_dir, ws_id)?;
        self.workspaces.retain(|w| w.id != ws_id);
        if self.active_workspace.as_ref().map(|w| w.id.as_str()) == Some(ws_id) {
            self.active_workspace = self.workspaces.first().cloned();
            if let Some(ref active) = self.active_workspace {
                let _ = workspaces::set_active_workspace(&self.data_dir, &active.id);
            }
        }
        self.reload_collections_and_environments()?;
        Ok(())
    }


    pub fn create_collection(&mut self, name: &str) -> AppResult<Collection> {
        if let Some(active_ws) = &self.active_workspace {
            let col = collections::create_collection(&self.data_dir, &active_ws.id, name)?;
            self.reload_collections_and_environments()?;
            Ok(col)
        } else {
            Err(veyak_error::AppError::Invalid("No active workspace".into()))
        }
    }

    pub fn create_folder(
        &mut self,
        collection_id: &str,
        parent_folder_id: Option<&str>,
        name: &str,
    ) -> AppResult<Folder> {
        let folder = collections::create_folder(
            &self.data_dir,
            collection_id,
            parent_folder_id,
            name,
        )?;
        self.reload_collections_and_environments()?;
        Ok(folder)
    }

    pub fn create_request(
        &mut self,
        collection_id: &str,
        folder_id: Option<&str>,
        name: &str,
    ) -> AppResult<RequestItem> {
        let req = collections::create_request(&self.data_dir, collection_id, folder_id, name)?;
        self.reload_collections_and_environments()?;
        Ok(RequestItem::Http(req))
    }

    pub fn create_ws_request(
        &mut self,
        collection_id: &str,
        folder_id: Option<&str>,
        name: &str,
    ) -> AppResult<RequestItem> {
        let req = collections::create_ws_request(&self.data_dir, collection_id, folder_id, name)?;
        self.reload_collections_and_environments()?;
        Ok(RequestItem::Http(req))
    }

    pub fn delete_request(&mut self, request_id: &str) -> AppResult<()> {
        collections::delete_request(&self.data_dir, request_id)?;
        self.reload_collections_and_environments()?;
        Ok(())
    }

    pub fn duplicate_request(&mut self, request_id: &str) -> AppResult<RequestItem> {
        let req = collections::duplicate_request(&self.data_dir, request_id)?;
        self.reload_collections_and_environments()?;
        Ok(req)
    }

    pub fn delete_folder(&mut self, folder_id: &str) -> AppResult<()> {
        collections::delete_folder(&self.data_dir, folder_id)?;
        self.reload_collections_and_environments()?;
        Ok(())
    }

    pub fn delete_collection(&mut self, collection_id: &str) -> AppResult<()> {
        collections::delete_collection(&self.data_dir, collection_id)?;
        self.reload_collections_and_environments()?;
        Ok(())
    }

    pub fn set_active_environment(&mut self, env_id: Option<&str>) -> AppResult<()> {
        environments::set_active_environment(&self.data_dir, None, env_id)?;
        self.active_environment_id = env_id.map(String::from);
        Ok(())
    }

    pub fn create_environment(&mut self, name: &str) -> AppResult<veyak_models::Environment> {
        let ws_id = self.active_workspace.as_ref().map(|w| w.id.as_str());
        let env = environments::create_environment(&self.data_dir, ws_id, "", name)?;
        self.reload_collections_and_environments()?;
        Ok(env)
    }

    pub fn delete_environment(&mut self, env_id: &str) -> AppResult<()> {
        environments::delete_environment(&self.data_dir, env_id)?;
        if self.active_environment_id.as_deref() == Some(env_id) {
            self.active_environment_id = None;
        }
        self.reload_collections_and_environments()?;
        Ok(())
    }

    pub fn add_or_update_variable(
        &mut self,
        env_id: &str,
        key: &str,
        value: &str,
    ) -> AppResult<()> {
        environments::set_env_variable(&self.data_dir, env_id, key.to_string(), value.to_string())?;
        self.reload_collections_and_environments()?;
        Ok(())
    }
}
