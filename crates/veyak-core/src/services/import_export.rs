use veyak_db::DataDir;
use veyak_error::AppResult;
use veyak_models::{ExportFormat, ImportFormat, ImportSummary};

pub fn import_data(
    dd: &DataDir,
    workspace_id: &str,
    target_collection_id: Option<&str>,
    content: &str,
    format: Option<ImportFormat>,
) -> AppResult<ImportSummary> {
    let format = format.unwrap_or(ImportFormat::Auto);
    veyak_import_export::import_data(
        dd,
        workspace_id,
        target_collection_id,
        content,
        format,
    )
}

pub fn import_file(
    dd: &DataDir,
    workspace_id: &str,
    target_collection_id: Option<&str>,
    file_path: &str,
    format: Option<ImportFormat>,
) -> AppResult<ImportSummary> {
    let format = format.unwrap_or(ImportFormat::Auto);
    veyak_import_export::import_file(
        dd,
        workspace_id,
        target_collection_id,
        file_path,
        format,
    )
}

pub fn detect_import_format(content: &str) -> ImportFormat {
    veyak_import_export::detect_format(content)
}

pub fn export_collection(
    dd: &DataDir,
    workspace_id: &str,
    collection_id: &str,
    format: ExportFormat,
) -> AppResult<String> {
    veyak_import_export::export_collection(dd, workspace_id, collection_id, format)
}

pub fn export_workspace(
    dd: &DataDir,
    workspace_id: &str,
    format: ExportFormat,
) -> AppResult<String> {
    veyak_import_export::export_workspace(dd, workspace_id, format)
}

pub fn export_environment(
    dd: &DataDir,
    workspace_id: &str,
    environment_id: &str,
    format: ExportFormat,
) -> AppResult<String> {
    veyak_import_export::export_environment(dd, workspace_id, environment_id, format)
}

pub fn save_file_to_disk(file_path: &str, content: &str) -> AppResult<()> {
    let path = std::path::Path::new(file_path);
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    std::fs::write(path, content.as_bytes())?;
    Ok(())
}
