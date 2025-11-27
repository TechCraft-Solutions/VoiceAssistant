/* models */
use crate::models::{response::Response, settings::SettingsModel, vlm_config::VlmConfig};

/* traits */
use crate::traits::vlm::VlmServiceFactory;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[allow(non_snake_case)]
pub struct VlmService {
  config: VlmConfig,
  logger: Logger,
}

impl VlmService {
  #[allow(non_snake_case)]
  pub fn new(config: VlmConfig, logger: Logger) -> Self {
    VlmService { config, logger }
  }

  #[allow(non_snake_case)]
  pub async fn generateWithImage(&mut self, prompt: &str, image_data: &str) -> Response<String> {
    self.logger.debug(&format!("VLM Service: Starting image generation with prompt length: {} characters and image data length: {} characters",
      prompt.len(), image_data.len()));

    if let Some(service) = self.config.createService(self.logger.clone()) {
      let providerName = service.getProviderName();
      match service.generateWithImage(prompt, image_data).await {
        Ok(text) => {
          self.logger.success(&format!(
            "VLM Service: Successfully generated {} characters of text using {}.",
            text.len(),
            providerName
          ));
          Response::success(
            format!(
              "Successfully generated {} characters of text using {}.",
              text.len(),
              providerName
            ),
            text,
          )
        }
        Err(e) => {
          self.logger.error(&format!(
            "VLM Service: Failed to generate text with {}: {}",
            providerName, e
          ));
          Response::new(
            crate::models::response::Status::Error,
            format!("Failed to generate text with {}: {}", providerName, e),
            format!("Failed to generate text with {}: {}", providerName, e),
          )
        }
      }
    } else {
      self.logger.error("VLM Service: VLM service not configured");
      Response::new(
        crate::models::response::Status::Error,
        "VLM service not configured.".to_string(),
        "VLM service not configured.".to_string(),
      )
    }
  }

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    self.logger.debug(&format!(
      "VLM Service: Updating configuration from settings, selected VLM: {}",
      settings.selectedVlm
    ));

    self.config.setFromSettings(settings);

    self.logger.success(&format!(
      "VLM Service: Configuration updated successfully, new provider: {}",
      settings.selectedVlm
    ));
  }

  #[allow(non_snake_case)]
  pub fn getVlmConfig(&self) -> &VlmConfig {
    &self.config
  }
}
