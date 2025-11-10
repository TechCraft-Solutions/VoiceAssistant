/* models */
use crate::models::{response::Response, settings::SettingsModel, vlm_config::VlmConfig};

/* traits */
use crate::traits::vlm::VlmServiceFactory;

#[allow(non_snake_case)]
pub struct VlmService {
  config: VlmConfig,
}

impl VlmService {
  #[allow(non_snake_case)]
  pub fn new(config: VlmConfig) -> Self {
    VlmService { config }
  }

  #[allow(non_snake_case)]
  pub async fn generateWithImage(&mut self, prompt: &str, image_data: &str) -> Response<String> {
    if let Some(service) = self.config.createService() {
      let providerName = service.getProviderName();
      match service.generateWithImage(prompt, image_data).await {
        Ok(text) => Response::success(
          format!(
            "Successfully generated {} characters of text using {}.",
            text.len(),
            providerName
          ),
          text,
        ),
        Err(e) => Response::new(
          crate::models::response::Status::Error,
          format!("Failed to generate text with {}: {}", providerName, e),
          format!("Failed to generate text with {}: {}", providerName, e),
        ),
      }
    } else {
      Response::new(
        crate::models::response::Status::Error,
        "VLM service not configured.".to_string(),
        "VLM service not configured.".to_string(),
      )
    }
  }

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    self.config.setFromSettings(settings);
  }

  #[allow(non_snake_case)]
  pub fn getVlmConfig(&self) -> &VlmConfig {
    &self.config
  }
}
