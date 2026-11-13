use crate::db;
use veyak_db::DataDir;
use veyak_error::AppResult;
use veyak_models::{ActiveState, Workspace};

pub fn list_workspaces(dd: &DataDir) -> AppResult<Vec<Workspace>> {
    db::workspaces::list_workspaces(dd)
}

pub fn create_workspace(dd: &DataDir, name: &str) -> AppResult<Workspace> {
    db::workspaces::create_workspace(dd, name)
}

pub fn rename_workspace(dd: &DataDir, id: &str, name: &str) -> AppResult<()> {
    db::workspaces::rename_workspace(dd, id, name)
}

pub fn delete_workspace(dd: &DataDir, id: &str) -> AppResult<()> {
    db::workspaces::delete_workspace(dd, id)
}

pub fn set_active_workspace(dd: &DataDir, id: &str) -> AppResult<()> {
    db::app_state::set_active_workspace(dd, id)
}

pub fn get_active_state(dd: &DataDir) -> AppResult<Option<Workspace>> {
    db::app_state::get_active_state(dd).and_then(|active_state| {
        if let Some(workspace_id) = active_state.active_workspace_id {
            db::workspaces::list_workspaces(dd)
                .map(|workspaces| workspaces.into_iter().find(|ws| ws.id == workspace_id))
        } else {
            Ok(None)
        }
    })
}

pub fn get_active_state_full(dd: &DataDir) -> AppResult<ActiveState> {
    db::app_state::get_active_state(dd)
}
