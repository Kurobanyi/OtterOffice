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
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&safe)
            .spawn()
            .map_err(|e| format!("No se pudo abrir el navegador: {e}"))?;
        Ok(())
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

const MAX_IMPORT_BYTES: u64 = 10 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExportKind {
    Json,
    Csv,
    Html,
}

impl ExportKind {
    #[cfg(target_os = "windows")]
    fn dialog_title(self) -> &'static str {
        match self {
            Self::Json => "Exportar progreso de OtterOffice",
            Self::Csv => "Exportar tabla CSV — OtterOffice",
            Self::Html => "Guardar constancia HTML — OtterOffice",
        }
    }

    #[cfg(target_os = "windows")]
    fn dialog_filter(self) -> &'static str {
        match self {
            Self::Json => "Archivo JSON (*.json)|*.json",
            Self::Csv => "Archivo CSV (*.csv)|*.csv",
            Self::Html => "Documento HTML (*.html)|*.html",
        }
    }

    #[cfg(target_os = "windows")]
    fn default_ext(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Csv => "csv",
            Self::Html => "html",
        }
    }
}

fn validate_export_filename(
    raw: &str,
    allowed: &[ExportKind],
) -> Result<(String, ExportKind), String> {
    let name = raw.trim();
    if name.is_empty() || name != raw || name.len() > 128 {
        return Err("Nombre de archivo inválido.".to_string());
    }
    if name.contains("..")
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err("El nombre de archivo contiene caracteres no permitidos.".to_string());
    }
    let lower = name.to_ascii_lowercase();
    let kind = if lower.ends_with(".json") {
        ExportKind::Json
    } else if lower.ends_with(".csv") {
        ExportKind::Csv
    } else if lower.ends_with(".html") {
        ExportKind::Html
    } else {
        return Err("Extensión de archivo no permitida.".to_string());
    };
    if !allowed.contains(&kind) {
        return Err("Tipo de archivo no permitido para esta operación.".to_string());
    }
    Ok((name.to_string(), kind))
}

fn validate_progress_filename(raw: &str) -> Result<String, String> {
    let (name, _) = validate_export_filename(raw, &[ExportKind::Json])?;
    Ok(name)
}

fn validate_progress_payload(contents: &str) -> Result<(), String> {
    if contents.len() as u64 > MAX_IMPORT_BYTES {
        return Err("El archivo supera el tamaño máximo permitido (10 MB).".to_string());
    }
    match serde_json::from_str::<serde_json::Value>(contents) {
        Ok(serde_json::Value::Object(_)) => Ok(()),
        _ => Err("El contenido no es un objeto JSON válido.".to_string()),
    }
}

fn validate_text_payload(contents: &str) -> Result<(), String> {
    if contents.len() as u64 > MAX_IMPORT_BYTES {
        return Err("El archivo supera el tamaño máximo permitido (10 MB).".to_string());
    }
    if contents.trim_matches('\u{feff}').trim().is_empty() {
        return Err("El contenido del archivo está vacío.".to_string());
    }
    Ok(())
}

#[cfg(any(target_os = "windows", test))]
fn read_progress_file_checked(path: &std::path::Path) -> Result<String, String> {
    let meta = std::fs::metadata(path)
        .map_err(|e| format!("No se pudo leer el archivo seleccionado: {e}"))?;
    if meta.len() > MAX_IMPORT_BYTES {
        return Err("El archivo supera el tamaño máximo permitido (10 MB).".to_string());
    }
    std::fs::read_to_string(path)
        .map_err(|e| format!("No se pudo leer el archivo seleccionado: {e}"))
}

#[cfg(target_os = "windows")]
fn run_powershell_dialog(script: &str, envs: &[(&str, &str)]) -> Result<Option<String>, String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-STA", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let output = cmd
        .output()
        .map_err(|e| format!("No se pudo abrir el diálogo de archivos: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = stderr.trim();
        if detail.is_empty() {
            return Err("El diálogo de archivos terminó con error.".to_string());
        }
        return Err(format!("No se pudo abrir el diálogo de archivos: {detail}"));
    }
    let raw = String::from_utf8(output.stdout)
        .map_err(|_| "La ruta seleccionada contiene caracteres inválidos.".to_string())?;
    let path = raw.trim_matches(|c| c == '\r' || c == '\n');
    if path.is_empty() {
        Ok(None)
    } else {
        Ok(Some(path.to_string()))
    }
}

#[cfg(target_os = "windows")]
fn pick_save_path(default_name: &str, kind: ExportKind) -> Result<Option<String>, String> {
    const SCRIPT: &str = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Windows.Forms
$owner = New-Object System.Windows.Forms.Form
$owner.TopMost = $true
$owner.StartPosition = 'Manual'
$owner.Location = New-Object System.Drawing.Point(-32000, -32000)
$owner.Size = New-Object System.Drawing.Size(1, 1)
$owner.ShowInTaskbar = $false
$dlg = New-Object System.Windows.Forms.SaveFileDialog
$dlg.Title = $env:OTTER_DLG_TITLE
$dlg.Filter = $env:OTTER_DLG_FILTER
$dlg.DefaultExt = $env:OTTER_DLG_EXT
$dlg.AddExtension = $true
$dlg.OverwritePrompt = $true
$dlg.FileName = $env:OTTER_DEFAULT_NAME
$downloads = Join-Path $env:USERPROFILE 'Downloads'
if (Test-Path $downloads) { $dlg.InitialDirectory = $downloads }
try {
  if ($dlg.ShowDialog($owner) -eq [System.Windows.Forms.DialogResult]::OK) {
    [Console]::Out.Write($dlg.FileName)
  }
} finally {
  $dlg.Dispose()
  $owner.Dispose()
}
"#;
    run_powershell_dialog(
        SCRIPT,
        &[
            ("OTTER_DEFAULT_NAME", default_name),
            ("OTTER_DLG_TITLE", kind.dialog_title()),
            ("OTTER_DLG_FILTER", kind.dialog_filter()),
            ("OTTER_DLG_EXT", kind.default_ext()),
        ],
    )
}

#[cfg(target_os = "windows")]
fn pick_open_json_path() -> Result<Option<String>, String> {
    const SCRIPT: &str = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Windows.Forms
$owner = New-Object System.Windows.Forms.Form
$owner.TopMost = $true
$owner.StartPosition = 'Manual'
$owner.Location = New-Object System.Drawing.Point(-32000, -32000)
$owner.Size = New-Object System.Drawing.Size(1, 1)
$owner.ShowInTaskbar = $false
$dlg = New-Object System.Windows.Forms.OpenFileDialog
$dlg.Title = 'Importar progreso de OtterOffice'
$dlg.Filter = 'Archivo JSON (*.json)|*.json'
$dlg.CheckFileExists = $true
$dlg.Multiselect = $false
$downloads = Join-Path $env:USERPROFILE 'Downloads'
if (Test-Path $downloads) { $dlg.InitialDirectory = $downloads }
try {
  if ($dlg.ShowDialog($owner) -eq [System.Windows.Forms.DialogResult]::OK) {
    [Console]::Out.Write($dlg.FileName)
  }
} finally {
  $dlg.Dispose()
  $owner.Dispose()
}
"#;
    run_powershell_dialog(SCRIPT, &[])
}

#[tauri::command]
async fn save_progress_file(filename: String, contents: String) -> Result<Option<String>, String> {
    let safe_name = validate_progress_filename(&filename)?;
    validate_progress_payload(&contents)?;
    #[cfg(target_os = "windows")]
    {
        tauri::async_runtime::spawn_blocking(move || {
            let Some(path) = pick_save_path(&safe_name, ExportKind::Json)? else {
                return Ok(None);
            };
            std::fs::write(&path, contents.as_bytes())
                .map_err(|e| format!("No se pudo guardar el archivo: {e}"))?;
            Ok(Some(path))
        })
        .await
        .map_err(|e| format!("Error al exportar el progreso: {e}"))?
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = safe_name;
        Err("El diálogo nativo de guardado solo está disponible en Windows.".to_string())
    }
}

#[tauri::command]
async fn save_text_file(filename: String, contents: String) -> Result<Option<String>, String> {
    let (safe_name, kind) = validate_export_filename(
        &filename,
        &[ExportKind::Json, ExportKind::Csv, ExportKind::Html],
    )?;
    match kind {
        ExportKind::Json => validate_progress_payload(&contents)?,
        ExportKind::Csv | ExportKind::Html => validate_text_payload(&contents)?,
    }
    #[cfg(target_os = "windows")]
    {
        tauri::async_runtime::spawn_blocking(move || {
            let Some(path) = pick_save_path(&safe_name, kind)? else {
                return Ok(None);
            };
            std::fs::write(&path, contents.as_bytes())
                .map_err(|e| format!("No se pudo guardar el archivo: {e}"))?;
            Ok(Some(path))
        })
        .await
        .map_err(|e| format!("Error al guardar el archivo: {e}"))?
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (safe_name, kind);
        Err("El diálogo nativo de guardado solo está disponible en Windows.".to_string())
    }
}

#[tauri::command]
async fn open_progress_file() -> Result<Option<String>, String> {
    #[cfg(target_os = "windows")]
    {
        tauri::async_runtime::spawn_blocking(move || {
            let Some(path) = pick_open_json_path()? else {
                return Ok(None);
            };
            let text = read_progress_file_checked(std::path::Path::new(&path))?;
            Ok(Some(text))
        })
        .await
        .map_err(|e| format!("Error al importar el progreso: {e}"))?
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("El diálogo nativo de apertura solo está disponible en Windows.".to_string())
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            get_app_version,
            check_for_update,
            install_update,
            open_external_url,
            save_progress_file,
            save_text_file,
            open_progress_file
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar OtterOffice");
}

#[cfg(test)]
mod tests {
    use super::{
        read_progress_file_checked, validate_export_filename, validate_external_url,
        validate_progress_filename, validate_progress_payload, validate_text_payload, ExportKind,
        MAX_IMPORT_BYTES,
    };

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

    #[test]
    fn validates_progress_filename_strictly() {
        assert_eq!(
            validate_progress_filename("OtterOffice-progreso-2026-12-28.json").unwrap(),
            "OtterOffice-progreso-2026-12-28.json"
        );
        assert!(validate_progress_filename("../evil.json").is_err());
        assert!(validate_progress_filename("C:\\temp\\a.json").is_err());
        assert!(validate_progress_filename("backup.txt").is_err());
        assert!(validate_progress_filename("a b.json").is_err());
        assert!(validate_progress_filename("a.json\n").is_err());
    }

    #[test]
    fn validates_csv_and_html_exports() {
        let allowed = &[ExportKind::Json, ExportKind::Csv, ExportKind::Html];
        assert_eq!(
            validate_export_filename("OtterOffice-sql-2026-12-30.csv", allowed).unwrap(),
            (
                "OtterOffice-sql-2026-12-30.csv".to_string(),
                ExportKind::Csv
            )
        );
        assert_eq!(
            validate_export_filename("OtterOffice-constancia-bi-2026-12-30.html", allowed).unwrap(),
            (
                "OtterOffice-constancia-bi-2026-12-30.html".to_string(),
                ExportKind::Html
            )
        );
        assert!(validate_export_filename("payload.exe", allowed).is_err());
        assert!(validate_text_payload("\u{feff}Col1,Col2\r\n1,2").is_ok());
        assert!(validate_text_payload("\u{feff}   ").is_err());
    }

    #[test]
    fn validates_progress_payload_json_and_size() {
        assert!(validate_progress_payload(r#"{"app":"OtterOffice","formato":1}"#).is_ok());
        assert!(validate_progress_payload("[1,2,3]").is_err());
        assert!(validate_progress_payload("{invalid").is_err());
        let oversized = format!(r#"{{"x":"{}"}}"#, "a".repeat(MAX_IMPORT_BYTES as usize));
        assert!(validate_progress_payload(&oversized).is_err());
    }

    #[test]
    fn reads_progress_file_with_size_limit() {
        let dir = std::env::temp_dir();
        let ok_path = dir.join("otteroffice_test_ok.json");
        std::fs::write(&ok_path, r#"{"app":"OtterOffice"}"#).unwrap();
        assert_eq!(
            read_progress_file_checked(&ok_path).unwrap(),
            r#"{"app":"OtterOffice"}"#
        );
        let _ = std::fs::remove_file(&ok_path);

        let big_path = dir.join("otteroffice_test_big.json");
        let file = std::fs::File::create(&big_path).unwrap();
        file.set_len(MAX_IMPORT_BYTES + 1).unwrap();
        drop(file);
        assert!(read_progress_file_checked(&big_path).is_err());
        let _ = std::fs::remove_file(&big_path);
    }
}
