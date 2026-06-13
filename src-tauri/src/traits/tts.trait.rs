use async_trait::async_trait;

/* helpers */
use crate::helpers::debug_logger::Logger;
use crate::traits::base::ProviderTrait;

#[async_trait]
pub trait TtsServiceTrait: ProviderTrait + Send + Sync {
  async fn text_to_speech_file(&mut self, text: &str, output_path: &str) -> Result<(), String>;
}

pub trait TtsServiceFactory: Send + Sync {
  fn create_service(&self, logger: Logger) -> Option<Box<dyn TtsServiceTrait>>;
}
