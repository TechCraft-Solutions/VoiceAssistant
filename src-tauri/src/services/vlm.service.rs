/* models */
use crate::models::{
  response::{Response, Status},
  settings::SettingsModel,
  vlm_config::VlmConfig,
};

/* traits */
use crate::traits::vlm::VlmServiceFactory;

/* helpers */
use crate::helpers::debug_logger::Logger;

pub struct VlmService {
  config: VlmConfig,
  logger: Logger,
}

impl VlmService {
  pub fn new(config: VlmConfig, logger: Logger) -> Self {
    VlmService { config, logger }
  }

  pub async fn generate_with_image(&mut self, prompt: &str, image_data: &str) -> Response<String> {
    self.logger.debug(&format!("VLM Service: Starting image generation with prompt length: {} characters and image data length: {} characters",
      prompt.len(), image_data.len()));

    if let Some(service) = self.config.create_service(self.logger.clone()) {
      let provider_name = service.get_provider_name();

      match service.generate_with_image(prompt, image_data).await {
        Ok(text) => {
          self.logger.success(&format!(
            "VLM Service: Successfully generated {} characters of text using {}.",
            text.len(),
            provider_name
          ));
          Response::success(
            format!(
              "Successfully generated {} characters of text using {}.",
              text.len(),
              provider_name
            ),
            text,
          )
        }
        Err(e) => {
          self.logger.error(&format!(
            "VLM Service: Failed to generate text with {}: {}",
            provider_name, e
          ));
          Response::new(
            Status::Error,
            format!("Failed to generate text with {}: {}", provider_name, e),
            format!("Failed to generate text with {}: {}", provider_name, e),
          )
        }
      }
    } else {
      self.logger.error("VLM Service: VLM service not configured");
      Response::new(
        Status::Error,
        "VLM service not configured.".to_string(),
        "VLM service not configured.".to_string(),
      )
    }
  }

  pub fn set_from_settings(&mut self, settings: &SettingsModel) {
    self.logger.debug(&format!(
      "VLM Service: Updating configuration from settings, selected VLM: {}",
      settings.selected_vlm
    ));

    self.config.set_from_settings(settings);

    self.logger.success(&format!(
      "VLM Service: Configuration updated successfully, new provider: {}",
      settings.selected_vlm
    ));
  }

  pub fn get_vlm_config(&self) -> &VlmConfig {
    &self.config
  }
}
