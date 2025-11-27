/* sys lib */
use async_trait::async_trait;
use tokio::sync::Mutex;

/* traits */
use crate::traits::stt::SttServiceTrait;

/* models */
use crate::models::voice_config::VoiceConfig;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[cfg(feature = "vosk")]
use vosk::{CompleteResult, DecodingState, Recognizer};

#[cfg(feature = "vosk")]
pub struct LocalSTTService {
  recognizer: Mutex<Recognizer>,
  logger: Option<Logger>,
}

#[cfg(feature = "vosk")]
impl LocalSTTService {
  #[allow(non_snake_case)]
  pub fn new(config: &VoiceConfig) -> Result<Self, String> {
    let model = config.loadVoskModel(&config.selectedLanguage)?;
    let recognizer = Recognizer::new(&model, 16000.0).ok_or("Failed to create recognizer")?;
    Ok(LocalSTTService {
      recognizer: Mutex::new(recognizer),
      logger: None,
    })
  }

  #[allow(non_snake_case)]
  pub fn setLogger(&mut self, logger: Logger) {
    self.logger = Some(logger);
  }

  #[allow(non_snake_case)]
  pub async fn recognizeSpeech(
    &self,
    audioBytes: &[i16],
    _language: &str,
  ) -> Result<String, String> {
    if let Some(ref logger) = self.logger {
      logger.debug(&format!(
        "Local STT Service: Starting speech recognition with {} audio samples",
        audioBytes.len()
      ));
    }

    let mut recognizer = self.recognizer.lock().await;

    match recognizer.accept_waveform(audioBytes) {
      Ok(DecodingState::Finalized) => {
        let result = recognizer.final_result();

        match result {
          CompleteResult::Single(single) => {
            let text = single.text.trim().to_string();
            if let Some(ref logger) = self.logger {
              logger.success(&format!(
                "Local STT Service: Successfully recognized speech: '{}'",
                text
              ));
            }
            Ok(text)
          }
          CompleteResult::Multiple(results) => {
            let text = results
              .alternatives
              .first()
              .map(|alt| alt.text.trim().to_string())
              .ok_or("No alternatives found".to_string())?;
            if let Some(ref logger) = self.logger {
              logger.success(&format!(
                "Local STT Service: Successfully recognized speech (multiple candidates): '{}'",
                text
              ));
            }
            Ok(text)
          }
        }
      }
      Ok(DecodingState::Running) => {
        if let Some(ref logger) = self.logger {
          logger.debug("Local STT Service: Recognition still running, not finalized");
        }
        Ok("".to_string())
      }
      Ok(DecodingState::Failed) => {
        if let Some(ref logger) = self.logger {
          logger.error("Local STT Service: Recognition failed");
        }
        println!("Recognition failed");
        Err("Recognition failed".to_string())
      }
      Err(e) => {
        if let Some(ref logger) = self.logger {
          logger.error(&format!("Local STT Service: Recognition error: {:?}", e));
        }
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
    #[cfg(feature = "vosk")]
    {
      self.recognizeSpeech(audioBytes, language).await
    }
    #[cfg(not(feature = "vosk"))]
    {
      println!("Local STT not available - vosk feature is disabled");
      Ok("".to_string())
    }
  }

  fn getProviderName(&self) -> &'static str {
    "Local STT"
  }
}
