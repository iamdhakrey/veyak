use crate::db;
use veyak_db::DataDir;
use veyak_error::AppResult;
use veyak_models::{AppSettings, Theme};

pub fn get_settings(dd: &DataDir) -> AppResult<AppSettings> {
    db::settings::get_settings(dd)
}

pub fn update_settings(dd: &DataDir, settings: &AppSettings) -> AppResult<()> {
    db::settings::update_settings(dd, settings)
}

pub fn list_themes(dd: &DataDir) -> AppResult<Vec<Theme>> {
    db::themes::list_themes(dd)
}

pub fn delete_theme(dd: &DataDir, id: &str) -> AppResult<()> {
    db::themes::delete_theme(dd, id)
}

pub fn set_active_theme(dd: &DataDir, id: &str) -> AppResult<()> {
    db::app_state::set_active_theme(dd, id)
}

pub async fn fetch_theme_preview(id: &str) -> AppResult<Theme> {
    db::themes::fetch_theme_preview(id).await
}

pub async fn install_theme(dd: &DataDir, id: &str) -> AppResult<Theme> {
    db::themes::install_theme(dd, id).await
}

pub fn save_theme(dd: &DataDir, theme: Theme) -> AppResult<Theme> {
    db::themes::save_theme(dd, theme)
}
