use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EndpointConfig {
    pub socket_path: String,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub endpoint: Option<EndpointConfig>,
    pub configured: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            endpoint: None,
            configured: false,
        }
    }
}

/// Get the settings file path
fn get_settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|mut path| {
            path.push("settings.json");
            path
        })
        .map_err(|e| format!("Failed to get config dir: {}", e))
}

/// Load settings from file
pub fn load_settings(app: &AppHandle) -> Result<AppSettings, String> {
    let path = get_settings_path(app)?;

    if !path.exists() {
        return Ok(AppSettings::default());
    }

    let content = fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read settings: {}", e))?;

    serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse settings: {}", e))
}

/// Save settings to file
pub fn save_settings(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let path = get_settings_path(app)?;

    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create config dir: {}", e))?;
    }

    let content = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Failed to serialize settings: {}", e))?;

    fs::write(&path, content)
        .map_err(|e| format!("Failed to write settings: {}", e))
}

#[tauri::command]
pub async fn get_settings(app: AppHandle) -> Result<AppSettings, String> {
    load_settings(&app)
}

#[tauri::command]
pub async fn save_endpoint(
    app: AppHandle,
    socket_path: String,
    label: Option<String>,
) -> Result<(), String> {
    let settings = AppSettings {
        endpoint: Some(EndpointConfig {
            socket_path,
            label,
        }),
        configured: true,
    };

    save_settings(&app, &settings)
}

#[tauri::command]
pub async fn is_configured(app: AppHandle) -> Result<bool, String> {
    let settings = load_settings(&app)?;
    Ok(settings.configured && settings.endpoint.is_some())
}
