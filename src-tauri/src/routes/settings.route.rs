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
pub async fn load_settings(state: State<'_, AppState>) -> Result<Response<SettingsModel>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Loading settings");

  let controller = state.settings_controller.lock().await;
  let result = controller.load_settings().await;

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
pub async fn save_settings(
  state: State<'_, AppState>,
  settings: SettingsModel,
) -> Result<Response<()>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Saving settings");

  let controller = state.settings_controller.lock().await;
  let result = controller.save_settings(settings).await;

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
pub async fn get_ollama_available_models(
  state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Getting Ollama available models");

  let controller = state.settings_controller.lock().await;
  let result = controller.get_ollama_available_models().await;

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
pub async fn open_folder_dialog(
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
pub async fn open_file_dialog(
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
pub async fn get_device_type() -> Result<String, String> {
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

#[tauri::command]
pub async fn get_vosk_model_status(
  state: State<'_, AppState>,
) -> Result<Response<serde_json::Value>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Getting Vosk model status");

  let controller = state.settings_controller.lock().await;
  let result = controller.get_vosk_model_status().await;

  match &result.status {
    Status::Success => {
      logger.success("Route: Vosk model status retrieved successfully");
    }
    _ => {
      logger.error(&format!("Route: Failed to get Vosk model status"));
    }
  }

  Ok(result)
}

#[tauri::command]
pub async fn download_vosk_model(
  state: State<'_, AppState>,
  language: String,
  targetPath: String,
) -> Result<Response<()>, String> {
  let logger = state.logger.clone();
  logger.debug(&format!(
    "Route: Downloading Vosk model for {} to {}",
    language, targetPath
  ));

  let controller = state.settings_controller.lock().await;
  let result = controller.download_vosk_model(language, targetPath).await;

  match &result.status {
    Status::Success => {
      logger.success("Route: Vosk model downloaded successfully");
    }
    _ => {
      logger.error(&format!(
        "Route: Failed to download Vosk model - {}",
        result.message
      ));
    }
  }

  Ok(result)
}

#[tauri::command]
pub async fn validate_model_path(
  state: State<'_, AppState>,
  language: String,
  path: String,
) -> Result<Response<bool>, String> {
  let logger = state.logger.clone();
  logger.debug(&format!(
    "Route: Validating model path for {} at {}",
    language, path
  ));

  let controller = state.settings_controller.lock().await;
  let result = controller.validate_model_path(language, path).await;

  match &result.status {
    Status::Success => {
      logger.success("Route: Model path validated successfully");
    }
    _ => {
      logger.error(&format!("Route: Failed to validate model path"));
    }
  }

  Ok(result)
}
