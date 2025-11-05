/* models */
use crate::models::{
  settings::SettingsModel, stt_config::SttConfig, voice_config::Language, voice_config::VoiceConfig,
};

#[allow(non_snake_case)]
pub struct SttService {
  config: SttConfig,
  voiceConfig: VoiceConfig,
}

impl SttService {
  #[allow(non_snake_case)]
  pub fn new(config: SttConfig, voiceConfig: VoiceConfig) -> Self {
    SttService {
      config,
      voiceConfig,
    }
  }

  #[allow(non_snake_case)]
  pub async fn recognizeSpeech(&mut self, audioBytes: &[i16]) -> Result<String, String> {
    if let Some(service) = self.config.getCurrentService(&self.voiceConfig) {
      let language = match self.voiceConfig.selectedLanguage {
        Language::English => "English",
        Language::Russian => "Russian",
      };
      service.recognizeSpeech(audioBytes, language).await
    } else {
      Err("STT service not configured.".to_string())
    }
  }

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    self.config.setFromSettings(settings);
  }
}
