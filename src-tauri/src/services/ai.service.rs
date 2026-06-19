/* models */
use crate::models::{
  ai_config::AiConfig,
  response::{Response, Status},
  settings::SettingsModel,
};

/* helpers */
use crate::utils::debug_logger::Logger;

/* traits */
use crate::traits::ai::AiServiceFactory;

pub struct AiService {
  config: AiConfig,
  logger: Logger,
}

impl AiService {
  pub fn new(config: AiConfig, logger: Logger) -> Self {
    AiService { config, logger }
  }

  pub async fn generate_text(&mut self, prompt: &str) -> Response {
    self.logger.debug(&format!(
      "AI Service: Starting text generation with prompt length: {} characters",
      prompt.len()
    ));

    if let Some(service) = self.config.create_service(self.logger.clone()) {
      let provider_name = service.get_provider_name();

      match service.generate_text(prompt).await {
        Ok(text) => {
          self.logger.success(&format!(
            "AI Service: Successfully generated {} characters of text using {}",
            text.len(),
            provider_name
          ));

          Response::success(
            format!(
              "Successfully generated {} characters of text using {}.",
              text.len(),
              provider_name
            ),
            serde_json::to_value(text).unwrap(),
          )
        }
        Err(e) => {
          self.logger.error(&format!(
            "AI Service: Failed to generate text with {}: {}",
            provider_name, e
          ));

          Response::error(
            Status::Error,
            format!("Failed to generate text with {}: {}", provider_name, e),
          )
        }
      }
    } else {
      self.logger.error("AI Service: AI service not configured");
      Response::error(Status::Error, "AI service not configured.".to_string())
    }
  }

  pub fn set_from_settings(&mut self, settings: &SettingsModel) {
    self.logger.debug(&format!(
      "AI Service: Updating configuration from settings, selected AI: {}",
      settings.selected_ai
    ));

    self.config.set_from_settings(settings);

    self.logger.success(&format!(
      "AI Service: Configuration updated successfully, new provider: {}",
      settings.selected_ai
    ));
  }

  pub fn get_ai_config(&self) -> &AiConfig {
    &self.config
  }
}
