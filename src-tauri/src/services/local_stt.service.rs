/* sys lib */
#[cfg(feature = "vosk")]
use async_trait::async_trait;

/* traits */
#[cfg(feature = "vosk")]
use crate::traits::base::ProviderTrait;
#[cfg(feature = "vosk")]
use crate::traits::stt::SttServiceTrait;

#[cfg(feature = "vosk")]
use crate::constants::SAMPLE_RATE;
#[cfg(feature = "vosk")]
use crate::helpers::debug_logger::Logger;
#[cfg(feature = "vosk")]
use crate::models::voice_config::{Language, VoiceConfig};
#[cfg(feature = "vosk")]
use vosk::{CompleteResult, Recognizer};

#[cfg(feature = "vosk")]
pub struct LocalSTTService {
  voice_config: VoiceConfig,
  logger: Logger,
}

#[cfg(feature = "vosk")]
impl LocalSTTService {
  pub fn new(config: VoiceConfig, logger: Logger) -> Result<Self, String> {
    let _ = config.load_vosk_model(&config.selected_language);

    Ok(LocalSTTService {
      voice_config: config,
      logger,
    })
  }

  pub async fn recognize_speech(
    &self,
    audio_bytes: &[i16],
    language: &str,
  ) -> Result<String, String> {
    let lang = match language {
      "English" => Language::English,
      "Russian" => Language::Russian,
      _ => Language::English,
    };

    let model = self.voice_config.load_vosk_model(&lang)?;

    let mut recognizer =
      Recognizer::new(&model, SAMPLE_RATE as f32).ok_or("Failed to create recognizer")?;

    recognizer
      .accept_waveform(audio_bytes)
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

#[cfg(feature = "vosk")]
#[async_trait]
impl SttServiceTrait for LocalSTTService {
  async fn recognize_speech(&self, audio_bytes: &[i16], language: &str) -> Result<String, String> {
    self.recognize_speech(audio_bytes, language).await
  }
}

#[cfg(feature = "vosk")]
impl ProviderTrait for LocalSTTService {
  fn get_provider_name(&self) -> &'static str {
    "Local (Vosk)"
  }
}
