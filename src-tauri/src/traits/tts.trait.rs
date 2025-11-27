use async_trait::async_trait;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[async_trait]
#[allow(non_snake_case)]
pub trait TtsServiceTrait: Send + Sync {
  async fn textToSpeechFile(&mut self, text: &str, outputPath: &str) -> Result<(), String>;
  fn getProviderName(&self) -> &'static str;
}

#[allow(non_snake_case)]
pub trait TtsServiceFactory: Send + Sync {
  fn createService(&self, logger: Logger) -> Option<Box<dyn TtsServiceTrait>>;
}
