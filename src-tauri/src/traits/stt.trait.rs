use async_trait::async_trait;

/* helpers */
use crate::helpers::debug_logger::Logger;
use crate::traits::base::ProviderTrait;

#[async_trait]
pub trait SttServiceTrait: ProviderTrait + Send + Sync {
  async fn recognize_speech(&self, audio_bytes: &[i16], language: &str) -> Result<String, String>;
  async fn start(&self, _language: &str) -> Result<(), String> {
    Ok(())
  }
  async fn stop(&self) -> Result<(), String> {
    Ok(())
  }
}

pub trait SttServiceFactory: Send + Sync {
  fn create_service(&self, logger: Logger) -> Option<Box<dyn SttServiceTrait>>;
}
