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
pub async fn getOllamaAvailableModels(state: State<'_, AppState>) -> Result<Vec<String>, String> {
  let controller = state.settingsController.lock().await;
  controller.getOllamaAvailableModels().await
}
