use chrono::Local;
use serde::Deserialize;
use std::process::Command;
use tauri::State;

use crate::db::{log_activity_and_seal, AppState};
use crate::models::UpdateCheckResult;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const GITHUB_LATEST_API: &str = "https://api.github.com/repos/GofranML/FranzReport/releases/latest";

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    size: u64,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    html_url: String,
    published_at: Option<String>,
    assets: Vec<GitHubAsset>,
}

pub fn parse_semver(v: &str) -> (u64, u64, u64) {
    let clean = v.trim().trim_start_matches('v').trim_start_matches('V');
    let core = clean.split('-').next().unwrap_or(clean);
    let mut parts = core.split('.');
    let major = parts.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    parse_semver(latest) > parse_semver(current)
}

fn new_hidden_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

#[tauri::command]
pub fn check_for_update() -> Result<UpdateCheckResult, String> {
    let current_version = env!("CARGO_PKG_VERSION").to_string();

    let output = new_hidden_command("curl.exe")
        .args([
            "-fsSL",
            "--max-time",
            "10",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: FranzReport-Updater",
            GITHUB_LATEST_API,
        ])
        .output()
        .map_err(|e| format!("Gagal menjalankan pemeriksaan update: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Gagal menghubungi GitHub Releases: {}", stderr.trim()));
    }

    let release: GitHubRelease = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("Gagal membaca data rilis GitHub: {e}"))?;

    let latest_version = release.tag_name.trim_start_matches('v').to_string();
    let has_update = is_newer_version(&latest_version, &current_version);

    let installer_asset = release
        .assets
        .iter()
        .find(|a| {
            let lower = a.name.to_lowercase();
            lower.ends_with("-setup.exe") || lower.ends_with(".exe")
        })
        .ok_or_else(|| "Installer Windows (.exe) belum tersedia pada rilis terbaru.".to_string())?;

    Ok(UpdateCheckResult {
        current_version,
        latest_version,
        has_update,
        release_name: release.name.unwrap_or_else(|| release.tag_name.clone()),
        release_notes: release.body.unwrap_or_default(),
        release_url: release.html_url,
        asset_name: installer_asset.name.clone(),
        asset_size: installer_asset.size,
        download_url: installer_asset.browser_download_url.clone(),
        published_at: release.published_at.unwrap_or_default(),
    })
}

#[tauri::command]
pub fn install_update(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    download_url: String,
    asset_name: String,
    latest_version: String,
) -> Result<String, String> {
    if !download_url.starts_with("https://github.com/GofranML/FranzReport/")
        && !download_url.starts_with("https://objects.githubusercontent.com/")
    {
        return Err("URL unduhan tidak valid atau tidak berasal dari repositori resmi.".into());
    }

    let current_version = env!("CARGO_PKG_VERSION");

    // 1. Pre-update safety backup: seal & checkpoint DB, then copy to backups/
    {
        let conn = state.conn.lock().map_err(|e| e.to_string())?;
        let actor = state.current_user.lock().ok().and_then(|g| g.clone());
        let _ = log_activity_and_seal(
            &conn,
            "APP_UPDATE_START",
            &format!("Memulai pembaruan aplikasi dari v{current_version} ke v{latest_version}"),
            Some("System"),
            None,
            None,
            actor.as_ref(),
        );
        conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .map_err(|e| format!("Gagal flush WAL sebelum update: {e}"))?;

        if let Some(app_dir) = state.db_path.parent() {
            let backups_dir = app_dir.join("backups");
            std::fs::create_dir_all(&backups_dir)
                .map_err(|e| format!("Gagal membuat folder backup: {e}"))?;
            let stamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
            let backup_file =
                backups_dir.join(format!("pre_update_v{current_version}_{stamp}.db"));
            std::fs::copy(&state.db_path, &backup_file)
                .map_err(|e| format!("Gagal mencadangkan database sebelum update: {e}"))?;
        }
    }

    // 2. Download installer to %TEMP%\FranzReport_Update\
    let safe_name: String = asset_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    if safe_name.is_empty() || !safe_name.to_lowercase().ends_with(".exe") {
        return Err("Nama file installer tidak valid.".into());
    }

    let temp_dir = std::env::temp_dir().join("FranzReport_Update");
    std::fs::create_dir_all(&temp_dir)
        .map_err(|e| format!("Gagal membuat folder sementara update: {e}"))?;
    let installer_path = temp_dir.join(&safe_name);
    let installer_str = installer_path.to_string_lossy().to_string();

    let dl = new_hidden_command("curl.exe")
        .args([
            "-fsSL",
            "--max-time",
            "180",
            "-H",
            "User-Agent: FranzReport-Updater",
            "-o",
            &installer_str,
            &download_url,
        ])
        .output()
        .map_err(|e| format!("Gagal mengunduh installer: {e}"))?;

    if !dl.status.success() {
        let stderr = String::from_utf8_lossy(&dl.stderr);
        return Err(format!("Unduhan installer gagal: {}", stderr.trim()));
    }

    let meta = std::fs::metadata(&installer_path)
        .map_err(|e| format!("File installer tidak ditemukan setelah diunduh: {e}"))?;
    if meta.len() < 100_000 {
        return Err("Ukuran file installer tidak valid (terlalu kecil).".into());
    }

    // 3. Launch NSIS installer silently (/S) via detached helper script, then relaunch app
    let current_exe = std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let script_path = temp_dir.join("apply_update.cmd");
    let script_content = format!(
        "@echo off\r\ntimeout /t 2 /nobreak >nul\r\nstart /wait \"\" \"{installer_str}\" /S\r\nif exist \"{current_exe}\" start \"\" \"{current_exe}\"\r\n"
    );
    std::fs::write(&script_path, script_content)
        .map_err(|e| format!("Gagal menyiapkan skrip pembaruan: {e}"))?;

    new_hidden_command("cmd.exe")
        .args(["/C", &script_path.to_string_lossy()])
        .spawn()
        .map_err(|e| format!("Gagal menjalankan installer pembaruan: {e}"))?;

    app.exit(0);
    Ok(installer_str)
}
