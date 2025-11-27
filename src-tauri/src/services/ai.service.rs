/* models */
use crate::models::{ai_config::AiConfig, response::Response, settings::SettingsModel};

/* traits */
use crate::traits::ai::AiServiceFactory;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[allow(non_snake_case)]
pub struct AiService {
  config: AiConfig,
  logger: Logger,
}

impl AiService {
  #[allow(non_snake_case)]
  pub fn new(config: AiConfig, logger: Logger) -> Self {
    AiService { config, logger }
  }

  #[allow(non_snake_case)]
  pub async fn generateText(&mut self, prompt: &str) -> Response {
    self.logger.debug(&format!(
      "AI Service: Starting text generation with prompt length: {} characters",
      prompt.len()
    ));

    if let Some(service) = self.config.createService(self.logger.clone()) {
      let providerName = service.getProviderName();

      match service.generateText(prompt).await {
        Ok(text) => {
          self.logger.success(&format!(
            "AI Service: Successfully generated {} characters of text using {}",
            text.len(),
            providerName
          ));

          Response::success(
            format!(
              "Successfully generated {} characters of text using {}.",
              text.len(),
              providerName
            ),
            serde_json::to_value(text).unwrap(),
          )
        }
        Err(e) => {
          self.logger.error(&format!(
            "AI Service: Failed to generate text with {}: {}",
            providerName, e
          ));

          Response::error(format!(
            "Failed to generate text with {}: {}",
            providerName, e
          ))
        }
      }
    } else {
      self.logger.error("AI Service: AI service not configured");
      Response::error("AI service not configured.".to_string())
    }
  }

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    self.logger.debug(&format!(
      "AI Service: Updating configuration from settings, selected AI: {}",
      settings.selectedAI
    ));

    self.config.setFromSettings(settings);

    self.logger.success(&format!(
      "AI Service: Configuration updated successfully, new provider: {}",
      settings.selectedAI
    ));
  }

  #[allow(non_snake_case)]
  pub fn getAiConfig(&self) -> &AiConfig {
    &self.config
  }
}
