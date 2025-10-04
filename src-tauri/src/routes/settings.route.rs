/* sys lib */
use crate::AppState;
use tauri::State;

/* models */
use crate::models::{response::Response, settings::SettingsModel};

#[tauri::command]
#[allow(non_snake_case)]
pub async fn loadSettings(state: State<'_, AppState>) -> Result<Response, String> {
  let controller = state.settingsController.lock().await;
  Ok(controller.loadSettings())
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn saveSettings(
  state: State<'_, AppState>,
  settings: SettingsModel,
) -> Result<Response, String> {
  let controller = state.settingsController.lock().await;
  Ok(controller.saveSettings(settings))
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn updateSetting(
  state: State<'_, AppState>,
  key: String,
  value: String,
) -> Result<Response, String> {
  let controller = state.settingsController.lock().await;
  Ok(controller.updateSetting(key, value))
}
