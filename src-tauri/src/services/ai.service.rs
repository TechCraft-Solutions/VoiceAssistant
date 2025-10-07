/* models */
use crate::models::{
  ai_config::{AiConfig, AiProvider},
  response::Response,
  settings::SettingsModel,
};

#[allow(non_snake_case)]
pub struct AiService {
  config: AiConfig,
}

impl AiService {
  #[allow(non_snake_case)]
  pub fn new(config: AiConfig) -> Self {
    AiService { config }
  }

  #[allow(non_snake_case)]
  pub async fn generateText(&mut self, prompt: &str) -> Response {
    match self.config.selectedProvider {
      AiProvider::GoogleGemini => {
        if let Some(service) = self.config.getGoogleGeminiService() {
          match service.generateText(prompt).await {
            Ok(text) => Response::success(
              format!("Successfully generated {} characters of text.", text.len()),
              serde_json::to_value(text).unwrap(),
            ),
            Err(e) => Response::error(format!("Failed to generate text with Google Gemini: {}", e)),
          }
        } else {
          Response::error("Google Gemini AI service not configured.".to_string())
        }
      }
      AiProvider::LmStudio => {
        if let Some(service) = self.config.getLmStudioService() {
          match service.generateText(prompt).await {
            Ok(text) => Response::success(
              format!("Successfully generated {} characters of text.", text.len()),
              serde_json::to_value(text).unwrap(),
            ),
            Err(e) => Response::error(format!("Failed to generate text with LM Studio: {}", e)),
          }
        } else {
          Response::error("LM Studio AI service not configured.".to_string())
        }
      }
      AiProvider::Ollama => {
        if let Some(service) = self.config.getOllamaService() {
          match service.generateText(prompt).await {
            Ok(text) => Response::success(
              format!("Successfully generated {} characters of text.", text.len()),
              serde_json::to_value(text).unwrap(),
            ),
            Err(e) => Response::error(format!("Failed to generate text with Ollama: {}", e)),
          }
        } else {
          Response::error("Ollama AI service not configured.".to_string())
        }
      }
    }
  }

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    self.config.setFromSettings(settings);
  }

  #[allow(non_snake_case)]
  pub fn getAiConfig(&self) -> &AiConfig {
    &self.config
  }
}
