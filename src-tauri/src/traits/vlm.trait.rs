/* sys lib */
use async_trait::async_trait;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[async_trait]
#[allow(non_snake_case)]
pub trait VlmServiceTrait: Send + Sync {
  async fn generateWithImage(&self, prompt: &str, image_data: &str) -> Result<String, String>;
  fn getProviderName(&self) -> &'static str;
}

#[allow(non_snake_case)]
pub trait VlmServiceFactory: Send + Sync {
  fn createService(&self, logger: Logger) -> Option<Box<dyn VlmServiceTrait>>;
}
