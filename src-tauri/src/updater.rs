use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter};
use tokio::io::AsyncWriteExt;

const RELEASES_API_URL: &str = "https://api.github.com/repos/dxbvivaan/project-blaze/releases/latest";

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
    let resp = client
        .get(RELEASES_API_URL)
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", "Viox-Updater/1.0")
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("GitHub API returned HTTP {}", resp.status()));
    }

    resp.json::<GitHubRelease>()
        .await
        .map_err(|e| format!("Invalid release JSON: {e}"))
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

#[cfg(target_os = "macos")]
fn current_app_bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    // .../Viox.app/Contents/MacOS/viox -> .../Viox.app
    let macos_dir = exe.parent()?;
    let contents_dir = macos_dir.parent()?;
    let app_dir = contents_dir.parent()?;
    if app_dir.extension().and_then(|e| e.to_str()) == Some("app") {
        Some(app_dir.to_path_buf())
    } else {
        None
    }
}

#[cfg(target_os = "macos")]
fn apply_macos_dmg_update(dmg_path: &PathBuf) -> Result<(), String> {
    use std::process::Command;

    let mount_dir = std::env::temp_dir().join("viox_update_mount");
    let _ = std::fs::remove_dir_all(&mount_dir);
    std::fs::create_dir_all(&mount_dir)
        .map_err(|e| format!("Failed to create mount dir: {e}"))?;

    let attach = Command::new("hdiutil")
        .args(["attach", "-nobrowse", "-quiet", "-mountpoint"])
        .arg(&mount_dir)
        .arg(dmg_path)
        .status()
        .map_err(|e| format!("Failed to run hdiutil attach: {e}"))?;

    if !attach.success() {
        return Err("Failed to mount update DMG".to_string());
    }

    let result = (|| -> Result<PathBuf, String> {
        let mut source_app: Option<PathBuf> = None;
        for entry in std::fs::read_dir(&mount_dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("app") {
                source_app = Some(path);
                break;
            }
        }
        let src_app = source_app.ok_or_else(|| "No .app bundle found inside DMG".to_string())?;
        let target_app = current_app_bundle().unwrap_or_else(|| PathBuf::from("/Applications/Viox.app"));

        let backup_app = target_app.with_extension("app.bak");
        let _ = std::fs::remove_dir_all(&backup_app);
        if target_app.exists() {
            std::fs::rename(&target_app, &backup_app)
                .map_err(|e| format!("Failed to backup current app: {e}"))?;
        }

        let copy_status = Command::new("ditto")
            .arg(&src_app)
            .arg(&target_app)
            .status()
            .map_err(|e| format!("Failed to copy new app bundle: {e}"))?;

        if !copy_status.success() {
            if backup_app.exists() {
                let _ = std::fs::rename(&backup_app, &target_app);
            }
            return Err("Failed to install new app bundle".to_string());
        }

        let _ = std::fs::remove_dir_all(&backup_app);
        let _ = Command::new("xattr").args(["-cr"]).arg(&target_app).status();
        Ok(target_app)
    })();

    let _ = Command::new("hdiutil")
        .args(["detach", "-quiet"])
        .arg(&mount_dir)
        .status();
    let _ = std::fs::remove_dir_all(&mount_dir);

    let installed_app = result?;
    let _ = Command::new("open").args(["-n"]).arg(&installed_app).spawn();
    std::process::exit(0);
}

#[cfg(target_os = "windows")]
fn apply_windows_exe_update(installer_path: &PathBuf) -> Result<(), String> {
    use std::process::Command;
    let exe = std::env::current_exe().map_err(|e| format!("Failed to locate exe: {e}"))?;
    let script = format!(
        "timeout /t 1 /nobreak >nul & \"{}\" /S & start \"\" \"{}\"",
        installer_path.display(),
        exe.display()
    );
    Command::new("cmd")
        .args(["/C", &script])
        .spawn()
        .map_err(|e| format!("Failed to launch updater: {e}"))?;
    std::process::exit(0);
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
        .header("User-Agent", "Viox-Updater/1.0")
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
    drop(file);

    let _ = app.emit_to(
        "chrome",
        "update-progress",
        UpdateProgress {
            percent: 100,
            status: "Installing update and restarting...".to_string(),
        },
    );

    #[cfg(target_os = "macos")]
    {
        apply_macos_dmg_update(&dest)?;
    }
    #[cfg(target_os = "windows")]
    {
        apply_windows_exe_update(&dest)?;
    }

    Ok(())
}
