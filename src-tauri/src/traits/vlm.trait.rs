/* sys lib */
use async_trait::async_trait;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[async_trait]
pub trait VlmServiceTrait: Send + Sync {
  async fn generate_with_image(&self, prompt: &str, image_data: &str) -> Result<String, String>;
  fn get_provider_name(&self) -> &'static str;
}

pub trait VlmServiceFactory: Send + Sync {
  fn create_service(&self, logger: Logger) -> Option<Box<dyn VlmServiceTrait>>;
}
