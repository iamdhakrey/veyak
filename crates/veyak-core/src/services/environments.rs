use crate::db;
use crate::http;
use std::collections::HashMap;
use veyak_db::DataDir;
use veyak_error::AppResult;
use veyak_models::{Environment, EnvironmentVariable, EnvironmentWithVariables};

pub fn list_environments(
    dd: &DataDir,
    workspace_id: Option<&str>,
    collection_id: Option<&str>,
) -> AppResult<Vec<EnvironmentWithVariables>> {
    let col_id = match collection_id {
        Some(cid) if !cid.is_empty() => cid.to_string(),
        _ => {
            if let Some(wid) = workspace_id {
                let cols = db::collections::list_collections(dd, wid)?;
                if let Some(first) = cols.into_iter().next() {
                    first.id
                } else {
                    return Ok(Vec::new());
                }
            } else {
                return Ok(Vec::new());
            }
        }
    };
    let ws_id = match workspace_id {
        Some(wid) if !wid.is_empty() => wid.to_string(),
        _ => db::collections::find_collection_workspace(dd, &col_id)?,
    };
    db::environments::list_environments(dd, &ws_id, &col_id)
}

pub fn list_variables(
    dd: &DataDir,
    workspace_id: Option<&str>,
    collection_id: Option<&str>,
    environment_id: &str,
) -> AppResult<Vec<EnvironmentVariable>> {
    let (ws_id, col_id) = match (workspace_id, collection_id) {
        (Some(wid), Some(cid)) if !wid.is_empty() && !cid.is_empty() => {
            (wid.to_string(), cid.to_string())
        }
        _ => db::environments::find_environment_location(dd, environment_id)?,
    };
    db::environments::list_variables(dd, &ws_id, &col_id, environment_id)
}

pub fn create_environment(
    dd: &DataDir,
    workspace_id: Option<&str>,
    collection_id: &str,
    name: &str,
) -> AppResult<Environment> {
    let ws_id = match workspace_id {
        Some(wid) if !wid.is_empty() => wid.to_string(),
        _ => db::collections::find_collection_workspace(dd, collection_id)?,
    };
    db::environments::create_environment(dd, &ws_id, collection_id, name)
}

pub fn rename_environment(
    dd: &DataDir,
    environment_id: &str,
    name: &str,
) -> AppResult<()> {
    db::environments::rename_environment(dd, environment_id, name)
}

pub fn delete_environment(
    dd: &DataDir,
    environment_id: &str,
) -> AppResult<()> {
    db::environments::delete_environment(dd, environment_id)
}

pub fn replace_variables(
    dd: &DataDir,
    environment_id: &str,
    variables: &[EnvironmentVariable],
) -> AppResult<()> {
    db::environments::replace_variables(dd, environment_id, variables)
}

pub fn set_active_environment(
    dd: &DataDir,
    collection_id: Option<&str>,
    environment_id: Option<&str>,
) -> AppResult<()> {
    db::app_state::set_active_environment(dd, collection_id, environment_id)
}

pub fn set_env_variable(
    dd: &DataDir,
    environment_id: &str,
    key: String,
    value: String,
) -> AppResult<()> {
    let mut map = HashMap::new();
    map.insert(key, value);
    http::apply_env_updates(dd, environment_id, map)
}
