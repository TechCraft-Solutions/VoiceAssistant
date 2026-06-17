/* sys lib */
use async_trait::async_trait;

/* helpers */
use crate::traits::base::ProviderTrait;
use crate::utils::debug_logger::Logger;

#[async_trait]
pub trait VlmServiceTrait: ProviderTrait + Send + Sync {
  async fn generate_with_image(&self, prompt: &str, image_data: &str) -> Result<String, String>;
}

pub trait VlmServiceFactory: Send + Sync {
  fn create_service(&self, logger: Logger) -> Option<Box<dyn VlmServiceTrait>>;
}
