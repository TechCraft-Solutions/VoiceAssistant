/* models */
use crate::models::{ai_config::AiConfig, response::Response, settings::SettingsModel};

/* traits */
use crate::traits::ai::AiServiceFactory;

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
    if let Some(service) = self.config.createService() {
      let providerName = service.getProviderName();
      match service.generateText(prompt).await {
        Ok(text) => Response::success(
          format!(
            "Successfully generated {} characters of text using {}.",
            text.len(),
            providerName
          ),
          serde_json::to_value(text).unwrap(),
        ),
        Err(e) => Response::error(format!(
          "Failed to generate text with {}: {}",
          providerName, e
        )),
      }
    } else {
      Response::error("AI service not configured.".to_string())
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
