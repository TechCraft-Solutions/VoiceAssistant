/* sys lib */
use async_trait::async_trait;

/* helpers */
use crate::helpers::debug_logger::Logger;
use crate::traits::base::ProviderTrait;

#[async_trait]
pub trait AiServiceTrait: ProviderTrait + Send + Sync {
  async fn generate_text(&self, prompt: &str) -> Result<String, String>;
}

pub trait AiServiceFactory: Send + Sync {
  fn create_service(&self, logger: Logger) -> Option<Box<dyn AiServiceTrait>>;
}
