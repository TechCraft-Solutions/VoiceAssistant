use async_trait::async_trait;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[async_trait]
pub trait TtsServiceTrait: Send + Sync {
  async fn text_to_speech_file(&mut self, text: &str, output_path: &str) -> Result<(), String>;
  fn get_provider_name(&self) -> &'static str;
}

pub trait TtsServiceFactory: Send + Sync {
  fn create_service(&self, logger: Logger) -> Option<Box<dyn TtsServiceTrait>>;
}
