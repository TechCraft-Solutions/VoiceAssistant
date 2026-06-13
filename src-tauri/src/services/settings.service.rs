/* sys lib */
use futures::StreamExt;
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::io::AsyncWriteExt;
use tokio::sync::Mutex as TokioMutex;

/* models */
use crate::models::{
  response::{Response, Status},
  settings::SettingsModel,
};

/* services */
use crate::services::{
  ai::AiService, base_crud_service::BaseCrudService, character_window::CharacterWindowService,
  debug_window::DebugWindowService, tts::TtsService, vlm::VlmService, voice::VoiceService,
};

/* handlers */
use crate::services::settings_handler::{build_settings_registry, HandlerServices};

/* helpers */
use crate::helpers::debug_logger::Logger;

pub struct SettingsService {
  app_handle: AppHandle,
  voice_service: Arc<tokio::sync::Mutex<VoiceService>>,
  tts_service: Arc<TokioMutex<TtsService>>,
  ai_service: Arc<TokioMutex<AiService>>,
  vlm_service: Arc<TokioMutex<VlmService>>,
  character_window_service: Arc<TokioMutex<CharacterWindowService>>,
  debug_window_service: Arc<TokioMutex<DebugWindowService>>,
  shared_settings: Arc<TokioMutex<SettingsModel>>,
  base_crud_service: Arc<BaseCrudService>,
  logger: Logger,
}

impl SettingsService {
  pub fn new(
    app_handle: AppHandle,
    voice_service: Arc<tokio::sync::Mutex<VoiceService>>,
    tts_service: Arc<TokioMutex<TtsService>>,
    ai_service: Arc<TokioMutex<AiService>>,
    vlm_service: Arc<TokioMutex<VlmService>>,
    character_window_service: Arc<TokioMutex<CharacterWindowService>>,
    debug_window_service: Arc<TokioMutex<DebugWindowService>>,
    shared_settings: Arc<TokioMutex<SettingsModel>>,
    base_crud_service: Arc<BaseCrudService>,
    logger: Logger,
  ) -> Self {
    Self {
      app_handle,
      voice_service,
      tts_service,
      ai_service,
      vlm_service,
      character_window_service,
      debug_window_service,
      shared_settings,
      base_crud_service,
      logger,
    }
  }

  pub async fn load_settings(&self) -> Response<SettingsModel> {
    self
      .logger
      .debug("Service: Starting to load settings from database");

    let settings = self
      .base_crud_service
      .get_settings()
      .await
      .unwrap_or_else(|e| {
        self.logger.error(&format!(
          "Service: Failed to load settings from database: {}",
          e
        ));
        None
      })
      .map(|entity| {
        let model: SettingsModel = entity.into();
        self.logger.debug(&format!(
          "Service: Loaded settings from database with theme: {}",
          model.current_theme
        ));
        model
      })
      .unwrap_or_else(|| {
        self
          .logger
          .debug("Service: No settings found in database, using defaults");
        SettingsModel::default()
      });

    let mut shared_settings_lock = self.shared_settings.lock().await;
    *shared_settings_lock = settings.clone();

    self.logger.success(&format!(
      "Service: Settings loaded successfully and stored in shared memory with theme: {}",
      settings.current_theme
    ));

    let response = Response::success("Settings loaded successfully".to_string(), settings);
    let _ = self
      .app_handle
      .emit("ResponseNotification", response.clone());
    response
  }

  pub async fn save_settings(&self, settings: SettingsModel) -> Response<()> {
    self.logger.info(&format!(
      "[SETTINGS_SERVICE] save_settings called. theme={}, debug_window_enabled={}, character_window_enabled={}",
      settings.current_theme, settings.debug_window_enabled, settings.character_window_enabled
    ));

    let current_settings = {
      let guard = self.shared_settings.lock().await;
      guard.clone()
    };
    self.logger.info(&format!(
      "[SETTINGS_SERVICE] current_settings debug_window_enabled={}, character_window_enabled={}",
      current_settings.debug_window_enabled, current_settings.character_window_enabled
    ));

    let entity: crate::entities::settings_entity::SettingsEntity = settings.clone().into();
    if let Err(e) = self.base_crud_service.save_settings(entity).await {
      self.logger.error(&format!(
        "Service: Failed to save settings to database: {}",
        e
      ));
      let response = Response::new(Status::Error, format!("Failed to save settings: {}", e), ());
      let _ = self
        .app_handle
        .emit("ResponseNotification", response.clone());
      return response;
    }

    self
      .logger
      .debug("Service: Settings saved to database successfully");

    let mut shared_settings_lock = self.shared_settings.lock().await;
    *shared_settings_lock = settings.clone();
    drop(shared_settings_lock);

    self
      .logger
      .debug("Service: Updating services with new settings");

    self.update_services(&settings, &current_settings);

    self.logger.success(&format!(
      "Service: Settings saved successfully with theme: {} and all services updated",
      settings.current_theme
    ));

    let _ = self.app_handle.emit("settings-changed", settings.clone());

    let response = Response::success("Settings saved successfully".to_string(), ());
    let _ = self
      .app_handle
      .emit("ResponseNotification", response.clone());
    self
      .logger
      .info("[SETTINGS_SERVICE] save_settings complete");
    response
  }

  pub fn update_services(&self, settings: &SettingsModel, current_settings: &SettingsModel) {
    self
      .logger
      .info("[SETTINGS_SERVICE] update_services called");
    let services = HandlerServices {
      voice_service: self.voice_service.clone(),
      tts_service: self.tts_service.clone(),
      ai_service: self.ai_service.clone(),
      vlm_service: self.vlm_service.clone(),
      character_window_service: self.character_window_service.clone(),
      debug_window_service: self.debug_window_service.clone(),
      app_handle: self.app_handle.clone(),
    };
    let registry = build_settings_registry(services, self.logger.clone());
    let keys = settings.get_keys();
    self.logger.info(&format!(
      "[SETTINGS_SERVICE] Processing {} keys",
      keys.len()
    ));

    for key in &keys {
      let value_changed = self.detect_change(key, settings, current_settings);
      if value_changed {
        self
          .logger
          .info(&format!("Service: Detected change in {} setting", key));
        self.logger.info(&format!(
          "[SETTINGS_SERVICE] Calling registry.handle for key: {}",
          key
        ));
      }
      registry.handle(key, settings, current_settings, self.logger.clone());
    }
    self
      .logger
      .info("[SETTINGS_SERVICE] update_services complete");
  }

  fn detect_change(
    &self,
    key: &str,
    settings: &SettingsModel,
    current_settings: &SettingsModel,
  ) -> bool {
    let changed = match key {
      "current_theme" => settings.current_theme != current_settings.current_theme,
      "selected_ai" => settings.selected_ai != current_settings.selected_ai,
      "selected_vlm" => settings.selected_vlm != current_settings.selected_vlm,
      "selected_tts" => settings.selected_tts != current_settings.selected_tts,
      "selected_stt" => settings.selected_stt != current_settings.selected_stt,
      "selected_voice_language" => {
        settings.selected_voice_language != current_settings.selected_voice_language
      }
      "open_ai_api_key" => settings.open_ai_api_key != current_settings.open_ai_api_key,
      "google_gemini_api_key" => {
        settings.google_gemini_api_key != current_settings.google_gemini_api_key
      }
      "anthropic_api_key" => settings.anthropic_api_key != current_settings.anthropic_api_key,
      "grok_api_key" => settings.grok_api_key != current_settings.grok_api_key,
      "deepseek_api_key" => settings.deepseek_api_key != current_settings.deepseek_api_key,
      "qwen_api_key" => settings.qwen_api_key != current_settings.qwen_api_key,
      "lm_studio_address" => settings.lm_studio_address != current_settings.lm_studio_address,
      "vlm_lm_studio_address" => {
        settings.vlm_lm_studio_address != current_settings.vlm_lm_studio_address
      }
      "ollama_address" => settings.ollama_address != current_settings.ollama_address,
      "selected_ollama_model" => {
        settings.selected_ollama_model != current_settings.selected_ollama_model
      }
      "local_tts_address" => settings.local_tts_address != current_settings.local_tts_address,
      "local_stt_models" => settings.local_stt_models != current_settings.local_stt_models,
      "wake_word" => settings.wake_word != current_settings.wake_word,
      "listening_timeout_seconds" => {
        settings.listening_timeout_seconds != current_settings.listening_timeout_seconds
      }
      "listen_to_app_audio" => settings.listen_to_app_audio != current_settings.listen_to_app_audio,
      "debug_window_enabled" => {
        let changed = settings.debug_window_enabled != current_settings.debug_window_enabled;
        self.logger.info(&format!(
          "[DETECT_CHANGE] debug_window_enabled: new={}, old={}, changed={}",
          settings.debug_window_enabled, current_settings.debug_window_enabled, changed
        ));
        changed
      }
      "character_window_enabled" => {
        let changed =
          settings.character_window_enabled != current_settings.character_window_enabled;
        self.logger.info(&format!(
          "[DETECT_CHANGE] character_window_enabled: new={}, old={}, changed={}",
          settings.character_window_enabled, current_settings.character_window_enabled, changed
        ));
        changed
      }
      _ => {
        self.logger.debug(&format!(
          "[DETECT_CHANGE] key '{}' using default _ => true",
          key
        ));
        true
      }
    };
    if changed {
      self
        .logger
        .info(&format!("[DETECT_CHANGE] key '{}' changed=true", key));
    }
    changed
  }

  pub async fn get_vosk_model_status(&self) -> std::collections::HashMap<String, String> {
    let mut status = std::collections::HashMap::new();

    let settings = self.shared_settings.lock().await;

    let check_model_exists = |path: &str| -> bool {
      if path.is_empty() {
        return false;
      }
      let model_path = std::path::Path::new(path);
      model_path.exists() && model_path.is_dir()
    };

    for model in &settings.local_stt_models {
      let model_status = if check_model_exists(&model.path) {
        "ready"
      } else {
        "not_found"
      };
      status.insert(model.language.to_lowercase(), model_status.to_string());
    }

    if !status.contains_key("english") {
      status.insert("english".to_string(), "not_found".to_string());
    }
    if !status.contains_key("russian") {
      status.insert("russian".to_string(), "not_found".to_string());
    }

    status
  }

  pub async fn download_vosk_model(
    &self,
    language: String,
    target_path: String,
  ) -> Result<(), String> {
    let model_url = match language.to_lowercase().as_str() {
      "english" => "https://alphacephei.com/vosk/models/vosk-model-en-us-0.5.zip",
      "russian" => "https://alphacephei.com/vosk/models/vosk-model-ru-0.5.zip",
      _ => return Err(format!("Unsupported language: {}", language)),
    };

    let target_dir = std::path::Path::new(&target_path);
    if !target_dir.exists() {
      std::fs::create_dir_all(target_dir)
        .map_err(|e| format!("Failed to create target directory: {}", e))?;
    }

    let zip_path = target_dir.join(format!("vosk-model-{}.zip", language.to_lowercase()));

    self.logger.debug(&format!(
      "Downloading Vosk model from {} to {:?}",
      model_url, zip_path
    ));

    let response = reqwest::get(model_url)
      .await
      .map_err(|e| format!("Failed to download model: {}", e))?;

    let mut stream = response.bytes_stream();

    let mut file = tokio::fs::File::create(&zip_path)
      .await
      .map_err(|e| format!("Failed to create zip file: {}", e))?;

    while let Some(chunk) = stream.next().await {
      let chunk = chunk.map_err(|e| format!("Download error: {}", e))?;
      file
        .write_all(&chunk)
        .await
        .map_err(|e| format!("Failed to write to zip file: {}", e))?;
    }

    self.logger.debug("Download complete, extracting model...");

    let zip_file =
      std::fs::File::open(&zip_path).map_err(|e| format!("Failed to open zip file: {}", e))?;
    let mut archive =
      zip::ZipArchive::new(zip_file).map_err(|e| format!("Failed to read zip archive: {}", e))?;

    archive
      .extract(target_dir)
      .map_err(|e| format!("Failed to extract model: {}", e))?;

    std::fs::remove_file(&zip_path).map_err(|e| format!("Failed to remove zip file: {}", e))?;

    self.logger.success(&format!(
      "Vosk model for {} downloaded and extracted to {}",
      language, target_path
    ));

    let model_folder_name = match language.to_lowercase().as_str() {
      "english" => "vosk-model-en-us-0.5",
      "russian" => "vosk-model-ru-0.5",
      _ => return Err(format!("Unsupported language: {}", language)),
    };

    let new_model_path = target_dir.join(model_folder_name);
    if new_model_path.exists() {
      let mut settings = self.shared_settings.lock().await;
      let existing_idx = settings
        .local_stt_models
        .iter()
        .position(|m| m.language.to_lowercase() == language.to_lowercase());

      if let Some(idx) = existing_idx {
        settings.local_stt_models[idx].path = new_model_path.to_string_lossy().to_string();
      } else {
        settings
          .local_stt_models
          .push(crate::models::settings::SettingsLocalModel {
            language: language.clone(),
            path: new_model_path.to_string_lossy().to_string(),
          });
      }
    }

    Ok(())
  }

  pub async fn validate_model_path(&self, language: String, path: String) -> bool {
    let model_path = std::path::Path::new(&path);

    if !model_path.exists() || !model_path.is_dir() {
      return false;
    }

    let required_files = match language.to_lowercase().as_str() {
      "english" | "russian" => vec!["am", "conf", "graph"],
      _ => return false,
    };

    for required in required_files {
      let required_path = model_path.join(required);
      if !required_path.exists() {
        return false;
      }
    }

    true
  }
}
