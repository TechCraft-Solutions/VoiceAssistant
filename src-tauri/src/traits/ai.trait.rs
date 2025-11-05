/* sys lib */
use async_trait::async_trait;

#[async_trait]
#[allow(non_snake_case)]
pub trait AiServiceTrait: Send + Sync {
  async fn generateText(&self, prompt: &str) -> Result<String, String>;
  fn getProviderName(&self) -> &'static str;
}

#[allow(non_snake_case)]
pub trait AiServiceFactory: Send + Sync {
  fn createService(&self) -> Option<Box<dyn AiServiceTrait>>;
}
