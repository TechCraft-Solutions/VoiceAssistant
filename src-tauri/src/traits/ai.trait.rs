/* sys lib */
use async_trait::async_trait;

/* helpers */
use crate::traits::base::ProviderTrait;
use crate::utils::debug_logger::Logger;

#[async_trait]
pub trait AiServiceTrait: ProviderTrait + Send + Sync {
  async fn generate_text(&self, prompt: &str) -> Result<String, String>;
}

pub trait AiServiceFactory: Send + Sync {
  fn create_service(&self, logger: Logger) -> Option<Box<dyn AiServiceTrait>>;
}
