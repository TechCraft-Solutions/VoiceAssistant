/* std lib */
use std::sync::Arc;
use tokio::sync::Mutex as AsyncMutex;

/* models */
use crate::models::{
  response::{Response, Status},
  settings::SettingsModel,
};

/* services */
use crate::services::{ai::AiService, ollama::OllamaService, settings::SettingsService};

/* helpers */
use crate::helpers::debug_logger::Logger;

#[allow(non_snake_case)]
pub struct SettingsController {
  pub settingsService: Arc<SettingsService>,
  pub aiService: Arc<AsyncMutex<AiService>>,
  logger: Logger,
}

impl SettingsController {
  #[allow(non_snake_case)]
  pub fn new(
    settingsService: Arc<SettingsService>,
    aiService: Arc<AsyncMutex<AiService>>,
    logger: Logger,
  ) -> Self {
    Self {
      settingsService,
      aiService,
      logger,
    }
  }

  #[allow(non_snake_case)]
  pub async fn loadSettings(&self) -> Response<SettingsModel> {
    self
      .logger
      .debug("Controller: Starting to load settings from service");

    let result = self.settingsService.loadSettings().await;
    if result.status == Status::Success {
      self.logger.success(&format!(
        "Controller: Settings loaded successfully, loaded settings with theme: {}",
        result.data.currentTheme
      ));
    } else {
      self.logger.error(&format!(
        "Controller: Failed to load settings from service - {}",
        result.message
      ));
    }

    result
  }

  #[allow(non_snake_case)]
  pub async fn saveSettings(&self, settings: SettingsModel) -> Response<()> {
    self.logger.debug(&format!(
      "Controller: Starting to save settings with theme: {}",
      settings.currentTheme
    ));

    let result = self.settingsService.saveSettings(settings).await;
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

  #[allow(non_snake_case)]
  pub async fn getOllamaAvailableModels(&self) -> Result<Vec<String>, String> {
    self
      .logger
      .debug("Controller: Starting to retrieve Ollama available models");

    let aiService = self.aiService.lock().await;
    let config = aiService.getAiConfig();
    if let Some(ollamaConfig) = &config.ollamaConfig {
      self.logger.debug(&format!(
        "Controller: Using Ollama address: {}",
        ollamaConfig.address
      ));

      let ollamaService = OllamaService::new(ollamaConfig.clone(), self.logger.clone());
      let result = ollamaService.getAvailableModels().await;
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
}
