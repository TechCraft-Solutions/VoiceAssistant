use async_trait::async_trait;

#[async_trait]
#[allow(non_snake_case)]
pub trait TtsServiceTrait: Send + Sync {
  async fn textToSpeechFile(&mut self, text: &str, outputPath: &str) -> Result<(), String>;
  fn getProviderName(&self) -> &'static str;
}

#[allow(non_snake_case)]
pub trait TtsServiceFactory: Send + Sync {
  fn createService(&self) -> Option<Box<dyn TtsServiceTrait>>;
}
