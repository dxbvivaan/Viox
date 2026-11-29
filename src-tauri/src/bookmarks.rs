use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub url: String,
    pub title: String,
}

fn bookmarks_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app data dir: {e}"))?;
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create app data dir: {e}"))?;
    Ok(dir.join("bookmarks.json"))
}

pub fn load_bookmarks(app: &AppHandle) -> Vec<Bookmark> {
    let Ok(path) = bookmarks_path(app) else {
        return Vec::new();
    };
    let Ok(data) = fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str(&data).unwrap_or_default()
}

pub fn save_bookmarks(app: &AppHandle, bookmarks: &[Bookmark]) -> Result<(), String> {
    let path = bookmarks_path(app)?;
    let json = serde_json::to_string_pretty(bookmarks)
        .map_err(|e| format!("Failed to serialize bookmarks: {e}"))?;
    fs::write(path, json).map_err(|e| format!("Failed to write bookmarks.json: {e}"))
}
