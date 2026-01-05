/* sys lib */
use async_trait::async_trait;

/* models */
use crate::models::voice_config::{Language, VoiceConfig};

/* helpers */
use crate::helpers::debug_logger::Logger;

/* traits */
use crate::traits::stt::SttServiceTrait;

#[cfg(feature = "vosk")]
use vosk::{CompleteResult, Recognizer};

#[cfg(feature = "vosk")]
#[allow(non_snake_case)]
pub struct LocalSTTService {
  voiceConfig: VoiceConfig,
  logger: Logger,
}

#[cfg(feature = "vosk")]
#[allow(non_snake_case)]
impl LocalSTTService {
  pub fn new(config: VoiceConfig, logger: Logger) -> Result<Self, String> {
    let _ = config.loadVoskModel(&config.selectedLanguage);

    Ok(LocalSTTService {
      voiceConfig: config,
      logger,
    })
  }

  pub async fn recognizeSpeech(
    &self,
    audioBytes: &[i16],
    language: &str,
  ) -> Result<String, String> {
    let lang = match language {
      "English" => Language::English,
      "Russian" => Language::Russian,
      _ => Language::English,
    };

    let model = self.voiceConfig.loadVoskModel(&lang)?;

    let mut recognizer = Recognizer::new(&model, 16000.0).ok_or("Failed to create recognizer")?;

    recognizer
      .accept_waveform(audioBytes)
      .map_err(|e| format!("Vosk error: {}", e))?;
    let result = recognizer.final_result();

    match result {
      CompleteResult::Single(single) => {
        let text = single.text.trim().to_string();
        if !text.is_empty() {
          self.logger.success(&format!(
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
        if !text.is_empty() {
          self.logger.success(&format!(
            "Local STT Service: Successfully recognized speech (multiple candidates): '{}'",
            text
          ));
        }
        Ok(text)
      }
    }
  }
}

#[async_trait]
#[allow(non_snake_case)]
impl SttServiceTrait for LocalSTTService {
  async fn recognizeSpeech(&self, audioBytes: &[i16], language: &str) -> Result<String, String> {
    self.recognizeSpeech(audioBytes, language).await
  }

  fn getProviderName(&self) -> &'static str {
    "Local (Vosk)"
  }
}
