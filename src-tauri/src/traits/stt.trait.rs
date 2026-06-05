use async_trait::async_trait;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[async_trait]
pub trait SttServiceTrait: Send + Sync {
  async fn recognize_speech(&self, audio_bytes: &[i16], language: &str) -> Result<String, String>;
  async fn start(&self, _language: &str) -> Result<(), String> {
    Ok(())
  }
  async fn stop(&self) -> Result<(), String> {
    Ok(())
  }
  fn get_provider_name(&self) -> &'static str;
}

pub trait SttServiceFactory: Send + Sync {
  fn create_service(&self, logger: Logger) -> Option<Box<dyn SttServiceTrait>>;
}
