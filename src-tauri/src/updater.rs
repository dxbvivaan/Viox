use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter};
use tokio::io::AsyncWriteExt;

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    body: Option<String>,
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub update_available: bool,
    pub current_version: String,
    pub latest_version: String,
    pub release_notes: String,
    pub download_url: Option<String>,
    pub asset_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgress {
    pub percent: u64,
    pub status: String,
}

fn parse_semver(v: &str) -> (u64, u64, u64) {
    let clean = v.trim().trim_start_matches('v');
    let mut parts = clean.split('.').map(|s| s.parse::<u64>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

fn select_platform_asset(assets: &[GitHubAsset]) -> Option<&GitHubAsset> {
    #[cfg(target_os = "macos")]
    {
        assets.iter().find(|a| a.name.ends_with(".dmg"))
    }
    #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
    {
        assets
            .iter()
            .find(|a| a.name.to_lowercase().contains("arm64") && a.name.ends_with(".exe"))
    }
    #[cfg(all(target_os = "windows", not(target_arch = "aarch64")))]
    {
        assets
            .iter()
            .find(|a| a.name.to_lowercase().contains("x64") && a.name.ends_with(".exe"))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        assets.first()
    }
}

async fn fetch_latest_release(client: &reqwest::Client) -> Result<GitHubRelease, String> {
    let endpoints = [
        "https://api.github.com/repos/dxbvivaan/Viox/releases/latest",
        "https://api.github.com/repos/dxbvivaan/project-blaze/releases/latest",
    ];
    let mut last_err = String::new();
    for url in endpoints {
        match client
            .get(url)
            .header("User-Agent", "Viox-Browser-Updater/1.0")
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => {
                return resp
                    .json::<GitHubRelease>()
                    .await
                    .map_err(|e| format!("Invalid release JSON: {e}"));
            }
            Ok(resp) => {
                last_err = format!("HTTP {} from {url}", resp.status());
            }
            Err(e) => {
                last_err = format!("Network error: {e}");
            }
        }
    }
    Err(last_err)
}

#[tauri::command]
pub async fn check_for_updates() -> Result<UpdateCheckResult, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let client = reqwest::Client::new();
    let release = fetch_latest_release(&client).await?;

    let update_available = parse_semver(&release.tag_name) > parse_semver(&current);
    let asset = select_platform_asset(&release.assets);

    Ok(UpdateCheckResult {
        update_available,
        current_version: current,
        latest_version: release.tag_name,
        release_notes: release.body.unwrap_or_default(),
        download_url: asset.map(|a| a.browser_download_url.clone()),
        asset_name: asset.map(|a| a.name.clone()),
    })
}

#[tauri::command]
pub async fn download_and_apply_update(
    app: AppHandle,
    download_url: String,
    asset_name: String,
) -> Result<(), String> {
    let client = reqwest::Client::new();
    let mut resp = client
        .get(&download_url)
        .header("User-Agent", "Viox-Browser-Updater/1.0")
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Download returned HTTP {}", resp.status()));
    }

    let total = resp.content_length().unwrap_or(0);
    let dest: PathBuf = std::env::temp_dir().join(&asset_name);
    let mut file = tokio::fs::File::create(&dest)
        .await
        .map_err(|e| format!("Failed to create temp file: {e}"))?;

    let mut downloaded: u64 = 0;
    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| format!("Stream read failed: {e}"))?
    {
        file.write_all(&chunk)
            .await
            .map_err(|e| format!("Write failed: {e}"))?;
        downloaded += chunk.len() as u64;
        let percent = if total > 0 {
            ((downloaded * 100) / total).min(100)
        } else {
            50
        };
        let _ = app.emit_to(
            "chrome",
            "update-progress",
            UpdateProgress {
                percent,
                status: format!("Downloading update... {percent}%"),
            },
        );
    }
    file.flush()
        .await
        .map_err(|e| format!("Flush failed: {e}"))?;

    let _ = app.emit_to(
        "chrome",
        "update-progress",
        UpdateProgress {
            percent: 100,
            status: "Applying update...".to_string(),
        },
    );

    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(&dest).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new(&dest).spawn();
    }

    app.restart();
}
