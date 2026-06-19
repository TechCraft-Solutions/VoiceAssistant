use crate::AppState;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

use crate::models::{
  response::{Response, Status},
  settings::SettingsModel,
};
use crate::utils::debug_logger::Logger;

#[tauri::command]
pub async fn load_settings(state: State<'_, AppState>) -> Result<Response<SettingsModel>, String> {
  let service = state.settings_state.service.clone();
  Ok(service.load_settings().await)
}

#[tauri::command]
pub async fn save_settings(
  state: State<'_, AppState>,
  settings: SettingsModel,
) -> Result<Response<()>, String> {
  let service = state.settings_state.service.clone();
  Ok(service.save_settings(settings).await)
}

#[tauri::command]
pub async fn get_ollama_available_models(
  state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
  let ai_service = state.ai_state.service.lock().await;
  let config = ai_service.get_ai_config();

  if let Some(ollama_config) = &config.ollama_config {
    let ollama_settings = crate::services::ai::generic_provider::OllamaSettings {
      address: ollama_config.address.clone(),
      model: ollama_config.model.clone(),
    };
    return ollama_settings.get_available_models(Logger::new()).await;
  }

  Err("Ollama configuration not found".to_string())
}

#[tauri::command]
pub async fn open_folder_dialog(
  app_handle: tauri::AppHandle,
  default_path: Option<String>,
) -> Result<Option<String>, String> {
  let mut dialog = app_handle.dialog().file();

  if let Some(path) = default_path {
    if let Ok(path) = std::path::PathBuf::from(path).canonicalize() {
      dialog = dialog.set_directory(path);
    }
  }

  let selected = dialog.set_title("Select a folder").blocking_pick_folder();

  match selected {
    Some(path) => Ok(Some(path.to_string())),
    None => Ok(None),
  }
}

#[tauri::command]
pub async fn open_file_dialog(
  app_handle: tauri::AppHandle,
  default_path: Option<String>,
) -> Result<Option<String>, String> {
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
    Some(path) => Ok(Some(path.to_string())),
    None => Ok(None),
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
  let service = state.settings_state.service.clone();
  let result = service.get_vosk_model_status().await;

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
  let service = state.settings_state.service.clone();
  match service.download_vosk_model(language, target_path).await {
    Ok(_) => Ok(Response::<()>::success(
      "Vosk model downloaded successfully".to_string(),
      (),
    )),
    Err(e) => Ok(Response::<()>::error(
      Status::Error,
      format!("Failed to download Vosk model: {}", e),
    )),
  }
}

#[tauri::command]
pub async fn validate_model_path(
  state: State<'_, AppState>,
  language: String,
  path: String,
) -> Result<Response<bool>, String> {
  let service = state.settings_state.service.clone();
  let result = service.validate_model_path(language, path).await;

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
  let expanded = crate::models::settings::expand_path(&path, &Logger::new());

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
  let path = crate::models::settings::DEFAULT_STT_MODEL_PATH;
  let expanded = crate::models::settings::expand_path(path, &Logger::new());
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
  let path = crate::models::settings::DEFAULT_TTS_MODEL_PATH;
  let expanded = crate::models::settings::expand_path(path, &Logger::new());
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
