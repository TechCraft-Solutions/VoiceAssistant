/* sys lib */
use crate::AppState;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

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
  appHandle: tauri::AppHandle,
  defaultPath: Option<String>,
) -> Result<Option<String>, String> {
  let mut dialog = appHandle.dialog().file();

  if let Some(path) = defaultPath {
    if let Ok(path) = std::path::PathBuf::from(path).canonicalize() {
      dialog = dialog.set_directory(path);
    }
  }

  let selected = dialog.set_title("Select a folder").blocking_pick_folder();

  match selected {
    Some(path) => {
      let path_str = path.to_string();
      Ok(Some(path_str))
    }
    None => Ok(None),
  }
}
