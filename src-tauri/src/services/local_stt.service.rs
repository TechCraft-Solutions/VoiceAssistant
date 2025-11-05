/* sys lib */
use async_trait::async_trait;
use std::sync::Arc;
use vosk::{Model, Recognizer};

/* traits */
use crate::traits::stt::SttServiceTrait;

/* models */
use crate::models::voice_config::VoiceConfig;

pub struct LocalSTTService {
  model: Arc<Model>,
}

impl LocalSTTService {
  #[allow(non_snake_case)]
  pub fn new(config: &VoiceConfig) -> Result<Self, String> {
    let model = config.loadVoskModel(&config.selectedLanguage)?;
    Ok(LocalSTTService { model })
  }

  #[allow(non_snake_case)]
  pub async fn recognizeSpeech(
    &self,
    audioBytes: &[i16],
    _language: &str,
  ) -> Result<String, String> {
    let mut recognizer =
      Recognizer::new(&self.model, 16000.0).ok_or("Failed to create recognizer")?;

    match recognizer.accept_waveform(audioBytes) {
      Ok(vosk::DecodingState::Finalized) => {
        let result = recognizer.final_result();
        match result {
          vosk::CompleteResult::Single(single) => Ok(single.text.trim().to_string()),
          vosk::CompleteResult::Multiple(results) => results
            .alternatives
            .first()
            .map(|alt| alt.text.trim().to_string())
            .ok_or("No alternatives found".to_string()),
        }
      }
      Ok(vosk::DecodingState::Running) => {
        // For partial results, we could return partial, but for simplicity, return empty
        Ok("".to_string())
      }
      _ => Err("Recognition failed".to_string()),
    }
  }
}

#[async_trait]
impl SttServiceTrait for LocalSTTService {
  #[allow(non_snake_case)]
  async fn recognizeSpeech(&self, audioBytes: &[i16], language: &str) -> Result<String, String> {
    self.recognizeSpeech(audioBytes, language).await
  }

  fn getProviderName(&self) -> &'static str {
    "Local STT"
  }
}
