use async_trait::async_trait;

/* helpers */
use crate::traits::base::ProviderTrait;
use crate::utils::debug_logger::Logger;

#[async_trait]
pub trait TtsServiceTrait: ProviderTrait + Send + Sync {
  async fn text_to_speech_file(&mut self, text: &str, output_path: &str) -> Result<(), String>;
}

pub trait TtsServiceFactory: Send + Sync {
  fn create_service(&self, logger: Logger) -> Option<Box<dyn TtsServiceTrait>>;
}
