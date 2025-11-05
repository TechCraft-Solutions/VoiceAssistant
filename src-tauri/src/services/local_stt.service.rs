/* sys lib */
use async_trait::async_trait;
use std::sync::Arc;
use tokio::sync::Mutex;
use vosk::{CompleteResult, DecodingState, Model, Recognizer};

/* traits */
use crate::traits::stt::SttServiceTrait;

/* models */
use crate::models::voice_config::VoiceConfig;

pub struct LocalSTTService {
  model: Arc<Model>,
  recognizer: Mutex<Recognizer>,
}

impl LocalSTTService {
  #[allow(non_snake_case)]
  pub fn new(config: &VoiceConfig) -> Result<Self, String> {
    let model = config.loadVoskModel(&config.selectedLanguage)?;
    let recognizer = Recognizer::new(&model, 16000.0).ok_or("Failed to create recognizer")?;
    Ok(LocalSTTService {
      model,
      recognizer: Mutex::new(recognizer),
    })
  }

  #[allow(non_snake_case)]
  pub async fn recognizeSpeech(
    &self,
    audioBytes: &[i16],
    _language: &str,
  ) -> Result<String, String> {
    let mut recognizer = self.recognizer.lock().await;

    match recognizer.accept_waveform(audioBytes) {
      Ok(DecodingState::Finalized) => {
        let result = recognizer.final_result();

        match result {
          CompleteResult::Single(single) => {
            let text = single.text.trim().to_string();
            Ok(text)
          }
          CompleteResult::Multiple(results) => {
            let text = results
              .alternatives
              .first()
              .map(|alt| alt.text.trim().to_string())
              .ok_or("No alternatives found".to_string())?;
            Ok(text)
          }
        }
      }
      Ok(DecodingState::Running) => Ok("".to_string()),
      Ok(DecodingState::Failed) => {
        println!("Recognition failed");
        Err("Recognition failed".to_string())
      }
      Err(e) => {
        println!("Recognition error: {:?}", e);
        Err(format!("Recognition error: {:?}", e))
      }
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
