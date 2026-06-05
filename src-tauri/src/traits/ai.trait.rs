/* sys lib */
use async_trait::async_trait;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[async_trait]
pub trait AiServiceTrait: Send + Sync {
  async fn generate_text(&self, prompt: &str) -> Result<String, String>;
  fn get_provider_name(&self) -> &'static str;
}

pub trait AiServiceFactory: Send + Sync {
  fn create_service(&self, logger: Logger) -> Option<Box<dyn AiServiceTrait>>;
}
