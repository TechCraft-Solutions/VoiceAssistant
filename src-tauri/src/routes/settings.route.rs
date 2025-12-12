/* sys lib */
use crate::AppState;
use tauri::{Manager, State};
use tauri_plugin_dialog::DialogExt;

/* helpers */
use crate::helpers::debug_logger::Logger;

/* models */
use crate::models::{
  response::{Response, Status},
  settings::SettingsModel,
};

#[tauri::command]
#[allow(non_snake_case)]
pub async fn loadSettings(state: State<'_, AppState>) -> Result<Response<SettingsModel>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Loading settings");

  let controller = state.settingsController.lock().await;
  let result = controller.loadSettings().await;

  if result.status == Status::Success {
    logger.success("Route: Settings loaded successfully");
  } else {
    logger.error(&format!(
      "Route: Failed to load settings - {}",
      result.message
    ));
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn saveSettings(
  state: State<'_, AppState>,
  settings: SettingsModel,
) -> Result<Response<()>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Saving settings");

  let controller = state.settingsController.lock().await;
  let result = controller.saveSettings(settings).await;

  if result.status == Status::Success {
    logger.success("Route: Settings saved successfully");
  } else {
    logger.error(&format!(
      "Route: Failed to save settings - {}",
      result.message
    ));
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn getOllamaAvailableModels(state: State<'_, AppState>) -> Result<Vec<String>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Getting Ollama available models");

  let controller = state.settingsController.lock().await;
  let result = controller.getOllamaAvailableModels().await;

  match &result {
    Ok(models) => logger.success(&format!(
      "Route: Retrieved {} Ollama available models",
      models.len()
    )),
    Err(e) => logger.error(&format!(
      "Route: Failed to get Ollama available models - {}",
      e
    )),
  }

  result
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn openFolderDialog(
  appHandle: tauri::AppHandle,
  defaultPath: Option<String>,
) -> Result<Option<String>, String> {
  if let Some(logger) = appHandle.try_state::<Logger>() {
    logger.inner().debug("Route: Opening folder dialog");
  }

  let mut dialog = appHandle.dialog().file();

  if let Some(path) = defaultPath {
    if let Ok(path) = std::path::PathBuf::from(path).canonicalize() {
      dialog = dialog.set_directory(path);
    }
  }

  let selected = dialog.set_title("Select a folder").blocking_pick_folder();

  match selected {
    Some(path) => {
      let pathStr = path.to_string();

      if let Some(logger) = appHandle.try_state::<Logger>() {
        logger
          .inner()
          .success(&format!("Route: Folder selected: {}", pathStr));
      }

      Ok(Some(pathStr))
    }
    None => {
      if let Some(logger) = appHandle.try_state::<Logger>() {
        logger.inner().debug("Route: Folder selection cancelled");
      }
      Ok(None)
    }
  }
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn openFileDialog(
  appHandle: tauri::AppHandle,
  defaultPath: Option<String>,
) -> Result<Option<String>, String> {
  if let Some(logger) = appHandle.try_state::<Logger>() {
    logger.inner().debug("Route: Opening file dialog");
  }

  let mut dialog = appHandle.dialog().file();

  if let Some(path) = defaultPath {
    if let Ok(path) = std::path::PathBuf::from(path).canonicalize() {
      dialog = dialog.set_directory(path);
    }
  }

  let selected = dialog
    .set_title("Select a TTS model file")
    .blocking_pick_file();

  match selected {
    Some(path) => {
      let pathStr = path.to_string();

      if let Some(logger) = appHandle.try_state::<Logger>() {
        logger
          .inner()
          .success(&format!("Route: File selected: {}", pathStr));
      }

      Ok(Some(pathStr))
    }
    None => {
      if let Some(logger) = appHandle.try_state::<Logger>() {
        logger.inner().debug("Route: File selection cancelled");
      }
      Ok(None)
    }
  }
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn getDeviceType() -> Result<String, String> {
  #[cfg(mobile)]
  {
    Ok("mobile".to_string())
  }
  #[cfg(desktop)]
  {
    Ok("desktop".to_string())
  }
  #[cfg(not(any(mobile, desktop)))]
  {
    Ok("unknown".to_string())
  }
}
