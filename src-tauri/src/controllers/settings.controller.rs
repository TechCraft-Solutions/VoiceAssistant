/* std lib */
use std::sync::{Arc, Mutex};
use tokio::sync::Mutex as AsyncMutex;

/* models */
use crate::models::{response::Response, settings::SettingsModel};

/* services */
use crate::services::{ai::AiService, ollama::OllamaService, settings::SettingsService};

#[allow(non_snake_case)]
pub struct SettingsController {
  pub settingsService: Arc<Mutex<SettingsService>>,
  pub aiService: Arc<AsyncMutex<AiService>>,
}

impl SettingsController {
  #[allow(non_snake_case)]
  pub fn new(
    settingsService: Arc<Mutex<SettingsService>>,
    aiService: Arc<AsyncMutex<AiService>>,
  ) -> Self {
    Self {
      settingsService,
      aiService,
    }
  }

  #[allow(non_snake_case)]
  pub fn loadSettings(&self) -> Response {
    let mut service = self.settingsService.lock().unwrap();
    service.loadSettings()
  }

  #[allow(non_snake_case)]
  pub fn saveSettings(&self, settings: SettingsModel) -> Response {
    let mut service = self.settingsService.lock().unwrap();
    service.saveSettings(settings)
  }

  #[allow(non_snake_case)]
  pub async fn getOllamaAvailableModels(&self) -> Result<Vec<String>, String> {
    let aiService = self.aiService.lock().await;
    let config = aiService.getAiConfig();
    if let Some(ollamaConfig) = &config.ollamaConfig {
      let ollamaService = OllamaService::new(ollamaConfig.clone());
      ollamaService.getAvailableModels().await
    } else {
      Err("Ollama configuration not found".to_string())
    }
  }
}
