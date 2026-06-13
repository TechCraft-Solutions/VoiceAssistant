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

/* providers */
use crate::services::ai::generic_provider::OllamaSettings;

#[tauri::command]
pub async fn load_settings(state: State<'_, AppState>) -> Result<Response<SettingsModel>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Loading settings");

  let service = state.settings_state.service.clone();
  let result = service.load_settings().await;

  if result.status == Status::Success {
    logger.success("Route: Settings loaded successfully");
    logger.info(&format!(
      "[ROUTE] load_settings returned. debug_window_enabled={}, character_window_enabled={}",
      result.data.debug_window_enabled, result.data.character_window_enabled
    ));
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
  logger.info(&format!(
    "[ROUTE] save_settings called. debug_window_enabled={}, character_window_enabled={}",
    settings.debug_window_enabled, settings.character_window_enabled
  ));

  let service = state.settings_state.service.clone();
  let result = service.save_settings(settings).await;
  let status_str = match result.status {
    Status::Success => "Success",
    Status::Info => "Info",
    Status::Warning => "Warning",
    Status::Error => "Error",
  };
  logger.info(&format!(
    "[ROUTE] save_settings: service returned. status={}, message={}",
    status_str, result.message
  ));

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

  let ai_service = state.ai_state.service.lock().await;
  let config = ai_service.get_ai_config();

  if let Some(ollama_config) = &config.ollama_config {
    logger.debug(&format!(
      "Route: Using Ollama address: {}",
      ollama_config.address
    ));

    let ollama_settings = OllamaSettings {
      address: ollama_config.address.clone(),
      model: ollama_config.model.clone(),
    };
    let result = ollama_settings.get_available_models(logger.clone()).await;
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
    return result;
  }

  Err("Ollama configuration not found".to_string())
}

#[tauri::command]
pub async fn open_folder_dialog(
  app_handle: tauri::AppHandle,
  default_path: Option<String>,
) -> Result<Option<String>, String> {
  if let Some(logger) = app_handle.try_state::<Logger>() {
    logger.inner().debug("Route: Opening folder dialog");
  }

  let mut dialog = app_handle.dialog().file();

  if let Some(path) = default_path {
    if let Ok(path) = std::path::PathBuf::from(path).canonicalize() {
      dialog = dialog.set_directory(path);
    }
  }

  let selected = dialog.set_title("Select a folder").blocking_pick_folder();

  match selected {
    Some(path) => {
      let path_str = path.to_string();

      if let Some(logger) = app_handle.try_state::<Logger>() {
        logger
          .inner()
          .success(&format!("Route: Folder selected: {}", path_str));
      }

      Ok(Some(path_str))
    }
    None => {
      if let Some(logger) = app_handle.try_state::<Logger>() {
        logger.inner().debug("Route: Folder selection cancelled");
      }
      Ok(None)
    }
  }
}

#[tauri::command]
pub async fn open_file_dialog(
  app_handle: tauri::AppHandle,
  default_path: Option<String>,
) -> Result<Option<String>, String> {
  if let Some(logger) = app_handle.try_state::<Logger>() {
    logger.inner().debug("Route: Opening file dialog");
  }

  let mut dialog = app_handle.dialog().file();

  if let Some(path) = default_path {
    if let Ok(path) = std::path::PathBuf::from(path).canonicalize() {
      dialog = dialog.set_directory(path);
    }
  }

  let selected = dialog
    .set_title("Select a TTS model file")
    .blocking_pick_file();

  match selected {
    Some(path) => {
      let path_str = path.to_string();

      if let Some(logger) = app_handle.try_state::<Logger>() {
        logger
          .inner()
          .success(&format!("Route: File selected: {}", path_str));
      }

      Ok(Some(path_str))
    }
    None => {
      if let Some(logger) = app_handle.try_state::<Logger>() {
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

  let service = state.settings_state.service.clone();
  let result = service.get_vosk_model_status().await;

  logger.success("Route: Vosk model status retrieved successfully");
  Ok(Response::success(
    "Vosk model status retrieved".to_string(),
    serde_json::json!(result),
  ))
}

#[tauri::command]
pub async fn download_vosk_model(
  state: State<'_, AppState>,
  language: String,
  target_path: String,
) -> Result<Response<()>, String> {
  let logger = state.logger.clone();
  logger.debug(&format!(
    "Route: Downloading Vosk model for {} to {}",
    language, target_path
  ));

  let service = state.settings_state.service.clone();
  match service.download_vosk_model(language, target_path).await {
    Ok(_) => {
      logger.success("Route: Vosk model downloaded successfully");
      Ok(Response::<()>::success(
        "Vosk model downloaded successfully".to_string(),
        (),
      ))
    }
    Err(e) => {
      logger.error(&format!("Route: Failed to download Vosk model - {}", e));
      Ok(Response::<()>::new(
        crate::models::response::Status::Error,
        format!("Failed to download Vosk model: {}", e),
        (),
      ))
    }
  }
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

  let service = state.settings_state.service.clone();
  let result = service.validate_model_path(language, path).await;

  if result {
    logger.success("Route: Model path validated successfully");
  } else {
    logger.error("Route: Failed to validate model path");
  }

  Ok(Response::success(
    if result {
      "Model path is valid".to_string()
    } else {
      "Model path is invalid".to_string()
    },
    result,
  ))
}

#[tauri::command]
pub async fn list_directory(
  state: State<'_, AppState>,
  path: String,
  filter_extension: Option<String>,
) -> Result<Response<Vec<String>>, String> {
  let logger = state.logger.clone();
  logger.debug(&format!("Route: Listing directory '{}'", path));
  let expanded = crate::models::settings::expand_path(&path, &logger);

  if !expanded.exists() {
    return Ok(Response {
      status: Status::Error,
      message: format!("Directory does not exist: {}", expanded.display()),
      data: vec![],
    });
  }

  let is_dir = expanded.is_dir();
  if !is_dir {
    return Ok(Response {
      status: Status::Error,
      message: format!("Path is not a directory: {}", expanded.display()),
      data: vec![],
    });
  }

  let entries = std::fs::read_dir(&expanded)
    .map_err(|e| format!("Failed to read directory: {}", e))?
    .filter_map(|entry| entry.ok())
    .map(|entry| entry.file_name().to_string_lossy().to_string())
    .filter(|name| {
      if let Some(ref ext) = filter_extension {
        if ext.is_empty() {
          return std::path::Path::new(&expanded.join(name)).is_dir();
        }
        name.ends_with(ext)
      } else {
        true
      }
    })
    .collect();

  Ok(Response {
    status: Status::Success,
    message: "Directory listed successfully".to_string(),
    data: entries,
  })
}

#[tauri::command]
pub fn get_default_stt_model_path(state: State<'_, AppState>) -> Result<Response<String>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Getting default STT model path");
  let path = crate::models::settings::DEFAULT_STT_MODEL_PATH;
  let expanded = crate::models::settings::expand_path(path, &logger);
  if !expanded.exists() {
    std::fs::create_dir_all(&expanded)
      .map_err(|e| format!("Failed to create default STT directory: {}", e))?;
  }
  Ok(Response {
    status: Status::Success,
    message: "Default STT model path retrieved".to_string(),
    data: expanded.to_string_lossy().to_string(),
  })
}

#[tauri::command]
pub fn get_default_tts_model_path(state: State<'_, AppState>) -> Result<Response<String>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Getting default TTS model path");
  let path = crate::models::settings::DEFAULT_TTS_MODEL_PATH;
  let expanded = crate::models::settings::expand_path(path, &logger);
  if !expanded.exists() {
    std::fs::create_dir_all(&expanded)
      .map_err(|e| format!("Failed to create default TTS directory: {}", e))?;
  }
  Ok(Response {
    status: Status::Success,
    message: "Default TTS model path retrieved".to_string(),
    data: expanded.to_string_lossy().to_string(),
  })
}
