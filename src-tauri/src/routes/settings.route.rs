/* sys lib */
use crate::AppState;
use tauri::State;

/* models */
use crate::models::{response::Response, settings::SettingsModel};

#[tauri::command]
#[allow(non_snake_case)]
pub async fn loadSettings(state: State<'_, AppState>) -> Result<Response<SettingsModel>, String> {
  let controller = state.settingsController.lock().await;
  Ok(controller.loadSettings().await)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn saveSettings(
  state: State<'_, AppState>,
  settings: SettingsModel,
) -> Result<Response<()>, String> {
  let controller = state.settingsController.lock().await;
  Ok(controller.saveSettings(settings).await)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn getOllamaAvailableModels(state: State<'_, AppState>) -> Result<Vec<String>, String> {
  let controller = state.settingsController.lock().await;
  controller.getOllamaAvailableModels().await
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn openFolderDialog(
  _appHandle: tauri::AppHandle,
  defaultPath: Option<String>,
) -> Result<Option<String>, String> {
  let mut dialog = rfd::AsyncFileDialog::new().set_title("Select Model Directory");
  if let Some(path) = defaultPath.as_ref() {
    if let Ok(path) = std::path::PathBuf::from(path).canonicalize() {
      dialog = dialog.set_directory(&path);
    }
  }
  let selected = dialog.pick_folder().await;
  match selected {
    Some(path) => Ok(Some(path.path().to_string_lossy().to_string())),
    None => Ok(None),
  }
}
