use crate::db;
use veyak_db::DataDir;
use veyak_error::AppResult;
use veyak_models::HistoryEntry;

pub fn list_history(dd: &DataDir, limit: i64) -> AppResult<Vec<HistoryEntry>> {
    db::history::list_history(dd, limit)
}

pub fn list_request_history(
    dd: &DataDir,
    request_id: &str,
    limit: i64,
) -> AppResult<Vec<HistoryEntry>> {
    db::history::list_request_history(dd, request_id, limit)
}

pub fn clear_history(dd: &DataDir) -> AppResult<()> {
    db::history::clear_history(dd)
}

pub fn clear_request_history(dd: &DataDir, request_id: &str) -> AppResult<()> {
    db::history::clear_request_history(dd, request_id)
}

pub fn delete_history_entry(dd: &DataDir, id: &str) -> AppResult<()> {
    db::history::delete_entry(dd, id)
}
