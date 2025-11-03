/* std lib */
use std::sync::Arc;
use tokio::sync::Mutex as AsyncMutex;

/* models */
use crate::models::{response::Response, settings::SettingsModel};

/* services */
use crate::services::{ai::AiService, ollama::OllamaService, settings::SettingsService};

#[allow(non_snake_case)]
pub struct SettingsController {
  pub settingsService: Arc<SettingsService>,
  pub aiService: Arc<AsyncMutex<AiService>>,
}

impl SettingsController {
  #[allow(non_snake_case)]
  pub fn new(settingsService: Arc<SettingsService>, aiService: Arc<AsyncMutex<AiService>>) -> Self {
    Self {
      settingsService,
      aiService,
    }
  }

  #[allow(non_snake_case)]
  pub async fn loadSettings(&self) -> Response<SettingsModel> {
    self.settingsService.loadSettings().await
  }

  #[allow(non_snake_case)]
  pub async fn saveSettings(&self, settings: SettingsModel) -> Response<()> {
    self.settingsService.saveSettings(settings).await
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
