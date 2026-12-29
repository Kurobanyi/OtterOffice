#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_updater::UpdaterExt;

#[derive(Serialize)]
struct UpdateInfo {
    available: bool,
    version: Option<String>,
    body: Option<String>,
}

#[tauri::command]
fn get_app_version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
async fn check_for_update(app: AppHandle) -> Result<UpdateInfo, String> {
    let updater = app.updater().map_err(|e| e.to_string())?;
    match updater.check().await.map_err(|e| e.to_string())? {
        Some(update) => Ok(UpdateInfo {
            available: true,
            version: Some(update.version),
            body: update.body,
        }),
        None => Ok(UpdateInfo {
            available: false,
            version: None,
            body: None,
        }),
    }
}

#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), String> {
    let updater = app.updater().map_err(|e| e.to_string())?;
    let update = updater
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "No hay actualizaciones disponibles.".to_string())?;

    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())?;

    app.restart();
}

fn validate_external_url(raw: &str) -> Result<String, String> {
    let url = raw.trim();
    if url.is_empty() || url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("URL externa inválida.".to_string());
    }
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| "Solo se permiten enlaces HTTPS.".to_string())?;
    let host = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if host != "learn.microsoft.com" && host != "github.com" {
        return Err(format!("Dominio externo no permitido: {host}"));
    }
    Ok(url.to_string())
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    let safe = validate_external_url(&url)?;
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", &safe])
            .spawn()
            .map_err(|e| format!("No se pudo abrir el navegador: {e}"))?;
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&safe)
            .spawn()
            .map_err(|e| format!("No se pudo abrir el navegador: {e}"))?;
        return Ok(());
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(&safe)
            .spawn()
            .map_err(|e| format!("No se pudo abrir el navegador: {e}"))?;
        Ok(())
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            get_app_version,
            check_for_update,
            install_update,
            open_external_url
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar OtterOffice");
}

#[cfg(test)]
mod tests {
    use super::validate_external_url;

    #[test]
    fn allows_microsoft_learn_and_github_https() {
        assert!(validate_external_url(
            "https://learn.microsoft.com/es-es/credentials/certifications/exams/mo-110/"
        )
        .is_ok());
        assert!(validate_external_url(
            "https://github.com/Kurobanyi/OtterOffice/issues/new?title=test&body=ok"
        )
        .is_ok());
    }

    #[test]
    fn rejects_non_https_and_other_hosts() {
        assert!(validate_external_url("http://learn.microsoft.com/").is_err());
        assert!(validate_external_url("https://example.com/").is_err());
        assert!(validate_external_url("javascript:alert(1)").is_err());
        assert!(validate_external_url("https://learn.microsoft.com.evil.com/").is_err());
        assert!(validate_external_url("https://learn.microsoft.com/\nfoo").is_err());
    }
}
