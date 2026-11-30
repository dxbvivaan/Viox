use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub ephemeral: bool,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileStore {
    pub active_profile_id: String,
    pub profiles: Vec<Profile>,
}

impl Default for ProfileStore {
    fn default() -> Self {
        Self {
            active_profile_id: "personal".to_string(),
            profiles: vec![
                Profile {
                    id: "personal".to_string(),
                    name: "Personal".to_string(),
                    ephemeral: false,
                    color: "#d97736".to_string(),
                },
                Profile {
                    id: "work".to_string(),
                    name: "Work".to_string(),
                    ephemeral: false,
                    color: "#a39e93".to_string(),
                },
                Profile {
                    id: "ephemeral".to_string(),
                    name: "Ephemeral".to_string(),
                    ephemeral: true,
                    color: "#6e7178".to_string(),
                },
            ],
        }
    }
}

fn store_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app data dir: {e}"))?;
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create app data dir: {e}"))?;
    Ok(dir.join("profiles.json"))
}

pub fn profile_data_dir(app: &AppHandle, profile_id: &str) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app data dir: {e}"))?
        .join("profiles")
        .join(profile_id);
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create profile dir: {e}"))?;
    Ok(dir)
}

pub fn load_profiles(app: &AppHandle) -> ProfileStore {
    let Ok(path) = store_path(app) else {
        return ProfileStore::default();
    };
    let Ok(data) = fs::read_to_string(path) else {
        return ProfileStore::default();
    };
    serde_json::from_str(&data).unwrap_or_default()
}

pub fn save_profiles(app: &AppHandle, store: &ProfileStore) -> Result<(), String> {
    let path = store_path(app)?;
    let json = serde_json::to_string_pretty(store)
        .map_err(|e| format!("Failed to serialize profiles: {e}"))?;
    fs::write(path, json).map_err(|e| format!("Failed to write profiles.json: {e}"))
}
