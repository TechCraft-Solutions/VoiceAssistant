/* std lib */
use std::sync::Arc;
use tokio::sync::Mutex as AsyncMutex;

/* models */
use crate::models::{
  response::{Response, Status},
  settings::SettingsModel,
};

/* services */
use crate::services::{ai::AiService, settings::SettingsService};

/* providers */
use crate::services::ai::generic_provider::OllamaSettings;

/* helpers */
use crate::helpers::debug_logger::Logger;

pub struct SettingsController {
  pub settings_service: Arc<SettingsService>,
  pub ai_service: Arc<AsyncMutex<AiService>>,
  logger: Logger,
}

impl SettingsController {
  pub fn new(
    settings_service: Arc<SettingsService>,
    ai_service: Arc<AsyncMutex<AiService>>,
    logger: Logger,
  ) -> Self {
    Self {
      settings_service,
      ai_service,
      logger,
    }
  }

  pub async fn load_settings(&self) -> Response<SettingsModel> {
    self
      .logger
      .debug("Controller: Starting to load settings from service");

    let result = self.settings_service.load_settings().await;
    if result.status == Status::Success {
      self.logger.success(&format!(
        "Controller: Settings loaded successfully, loaded settings with theme: {}",
        result.data.current_theme
      ));
    } else {
      self.logger.error(&format!(
        "Controller: Failed to load settings from service - {}",
        result.message
      ));
    }

    result
  }

  pub async fn save_settings(&self, settings: SettingsModel) -> Response<()> {
    self.logger.info(&format!(
      "Controller: Starting to save settings with theme: {}, debug_window_enabled: {}, character_window_enabled: {}",
      settings.current_theme, settings.debug_window_enabled, settings.character_window_enabled
    ));

    let result = self.settings_service.save_settings(settings).await;
    if result.status == Status::Success {
      self
        .logger
        .success("Controller: Settings saved successfully and services updated");
    } else {
      self.logger.error(&format!(
        "Controller: Failed to save settings to service - {}",
        result.message
      ));
    }

    result
  }

  pub async fn get_ollama_available_models(&self) -> Result<Vec<String>, String> {
    self
      .logger
      .debug("Controller: Starting to retrieve Ollama available models");

    let ai_service = self.ai_service.lock().await;
    let config = ai_service.get_ai_config();
    if let Some(ollama_config) = &config.ollama_config {
      self.logger.debug(&format!(
        "Controller: Using Ollama address: {}",
        ollama_config.address
      ));

      let ollama_settings = OllamaSettings {
        address: ollama_config.address.clone(),
        model: ollama_config.model.clone(),
      };
      let result = ollama_settings
        .get_available_models(self.logger.clone())
        .await;
      match &result {
        Ok(models) => self.logger.success(&format!(
          "Controller: Successfully retrieved {} Ollama available models",
          models.len()
        )),
        Err(e) => self.logger.error(&format!(
          "Controller: Failed to retrieve Ollama available models - {}",
          e
        )),
      }

      result
    } else {
      self
        .logger
        .error("Controller: Ollama configuration not found in AI service");
      Err("Ollama configuration not found".to_string())
    }
  }

  pub async fn get_vosk_model_status(&self) -> Response<serde_json::Value> {
    self.logger.debug("Controller: Getting Vosk model status");

    let status = self.settings_service.get_vosk_model_status().await;
    Response::success(
      "Vosk model status retrieved".to_string(),
      serde_json::json!(status),
    )
  }

  pub async fn download_vosk_model(&self, language: String, target_path: String) -> Response<()> {
    self.logger.debug(&format!(
      "Controller: Downloading Vosk model for {} to {}",
      language, target_path
    ));

    let result = self
      .settings_service
      .download_vosk_model(language, target_path)
      .await;

    match result {
      Ok(_) => Response::<()>::success("Vosk model downloaded successfully".to_string(), ()),
      Err(e) => Response::<()>::new(
        crate::models::response::Status::Error,
        format!("Failed to download Vosk model: {}", e),
        (),
      ),
    }
  }

  pub async fn validate_model_path(&self, language: String, path: String) -> Response<bool> {
    self.logger.debug(&format!(
      "Controller: Validating model path for {} at {}",
      language, path
    ));

    let result = self
      .settings_service
      .validate_model_path(language, path)
      .await;
    Response::success(
      if result {
        "Model path is valid".to_string()
      } else {
        "Model path is invalid".to_string()
      },
      result,
    )
  }
}
