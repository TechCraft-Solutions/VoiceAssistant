/* sys lib */
use tts::Tts;

/* models */
use crate::models::tts_config::LocalTtsConfig;

pub struct LocalTtsService {
  tts: Tts,
  #[allow(dead_code)]
  config: LocalTtsConfig,
}

impl LocalTtsService {
  #[allow(non_snake_case)]
  pub fn new(config: LocalTtsConfig) -> Self {
    let tts = Tts::default().expect("Failed to initialize TTS");
    LocalTtsService { tts, config }
  }

  #[allow(non_snake_case)]
  pub async fn textToSpeech(&mut self, text: &str) -> Result<(), String> {
    self
      .tts
      .speak(text, true)
      .map_err(|e| format!("Failed to speak: {}", e))
      .map(|_| ())
  }
}
