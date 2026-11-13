use crate::db;
use veyak_db::DataDir;
use veyak_error::AppResult;
use veyak_models::{AdditionType, ApiRequest, Collection, CollectionTree, Folder, RequestItem};

pub fn get_addition_types() -> Vec<AdditionType> {
    vec![
        AdditionType {
            id: "request".into(),
            label: "Add HTTP Request".into(),
            icon: "FilePlus".into(),
        },
        AdditionType {
            id: "ws".into(),
            label: "Add WebSocket".into(),
            icon: "FilePlus".into(),
        },
        AdditionType {
            id: "grpc".into(),
            label: "Add gRPC Request".into(),
            icon: "FilePlus".into(),
        },
        AdditionType {
            id: "graphql".into(),
            label: "Add GraphQL Request".into(),
            icon: "FilePlus".into(),
        },
        AdditionType {
            id: "folder".into(),
            label: "Add Folder".into(),
            icon: "FolderPlus".into(),
        },
    ]
}

pub fn list_collections(dd: &DataDir, workspace_id: &str) -> AppResult<Vec<Collection>> {
    db::collections::list_collections(dd, workspace_id)
}

pub fn get_collection_tree(
    dd: &DataDir,
    workspace_id: &str,
    collection_id: &str,
) -> AppResult<CollectionTree> {
    db::collections::get_collection_tree(dd, workspace_id, collection_id)
}

pub fn get_collection_trees(
    dd: &DataDir,
    workspace_id: &str,
) -> AppResult<Vec<CollectionTree>> {
    db::collections::get_collection_trees(dd, workspace_id)
}

pub fn create_collection(
    dd: &DataDir,
    workspace_id: &str,
    name: &str,
) -> AppResult<Collection> {
    db::collections::create_collection(dd, workspace_id, name)
}

pub fn rename_collection(
    dd: &DataDir,
    collection_id: &str,
    name: &str,
) -> AppResult<()> {
    db::collections::rename_collection(dd, collection_id, name)
}

pub fn delete_collection(dd: &DataDir, collection_id: &str) -> AppResult<()> {
    db::collections::delete_collection(dd, collection_id)
}

pub fn clone_collection(
    dd: &DataDir,
    collection_id: &str,
) -> AppResult<Collection> {
    db::collections::clone_collection(dd, collection_id)
}

pub fn create_folder(
    dd: &DataDir,
    collection_id: &str,
    parent_folder_id: Option<&str>,
    name: &str,
) -> AppResult<Folder> {
    db::collections::create_folder(dd, collection_id, parent_folder_id, name)
}

pub fn delete_folder(dd: &DataDir, folder_id: &str) -> AppResult<()> {
    db::collections::delete_folder(dd, folder_id)
}

pub fn rename_folder(
    dd: &DataDir,
    collection_id: &str,
    folder_id: &str,
    name: &str,
) -> AppResult<()> {
    db::collections::rename_folder(dd, collection_id, folder_id, name)
}

pub fn get_request(dd: &DataDir, request_id: &str) -> AppResult<RequestItem> {
    db::collections::get_request(dd, request_id)
}

pub fn create_request(
    dd: &DataDir,
    collection_id: &str,
    folder_id: Option<&str>,
    name: &str,
) -> AppResult<ApiRequest> {
    db::collections::create_request(dd, collection_id, folder_id, name)
}

pub fn create_ws_request(
    dd: &DataDir,
    collection_id: &str,
    folder_id: Option<&str>,
    name: &str,
) -> AppResult<ApiRequest> {
    db::collections::create_ws_request(dd, collection_id, folder_id, name)
}

pub fn delete_request(dd: &DataDir, request_id: &str) -> AppResult<()> {
    db::collections::delete_request(dd, request_id)
}

pub fn rename_request(
    dd: &DataDir,
    request_id: &str,
    name: &str,
) -> AppResult<()> {
    db::collections::rename_request(dd, request_id, name)
}

pub fn duplicate_request(
    dd: &DataDir,
    request_id: &str,
) -> AppResult<RequestItem> {
    db::collections::duplicate_request(dd, request_id)
}

pub fn save_request(dd: &DataDir, request: &RequestItem) -> AppResult<()> {
    db::collections::save_request(dd, request)?;
    db::app_state::set_active_request(dd, Some(&request.id()))?;
    Ok(())
}

pub fn set_active_collection(
    dd: &DataDir,
    collection_id: Option<&str>,
) -> AppResult<()> {
    db::app_state::set_active_collection(dd, collection_id)
}

pub fn move_item(
    dd: &DataDir,
    request_id: &str,
    item_type: &str,
    target_folder_id: Option<&str>,
    new_sort_order: i64,
) -> AppResult<()> {
    match item_type {
        "request" => db::collections::move_request(
            dd,
            request_id,
            target_folder_id,
            new_sort_order,
        ),
        "folder" => db::collections::move_folder(
            dd,
            request_id,
            target_folder_id,
            new_sort_order,
        ),
        _ => Err(veyak_error::AppError::Invalid(format!(
            "Invalid item type: {}",
            item_type
        ))),
    }
}
