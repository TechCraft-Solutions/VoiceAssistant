use async_trait::async_trait;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[async_trait]
#[allow(non_snake_case)]
pub trait SttServiceTrait: Send + Sync {
  async fn recognizeSpeech(&self, audioBytes: &[i16], language: &str) -> Result<String, String>;
  fn getProviderName(&self) -> &'static str;
}

#[allow(non_snake_case)]
pub trait SttServiceFactory: Send + Sync {
  fn createService(&self, logger: Logger) -> Option<Box<dyn SttServiceTrait>>;
}
