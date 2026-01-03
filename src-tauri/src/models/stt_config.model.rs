/* sys lib */
use serde::{Deserialize, Serialize};

/* helpers */
use crate::helpers::debug_logger::Logger;

/* services */
use crate::services::{google_stt::GoogleSTTService, local_stt::LocalSTTService};

/* traits */
use crate::traits::stt::{SttServiceFactory, SttServiceTrait};

/* models */
use crate::models::{settings::SettingsModel, voice_config::VoiceConfig};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Hash)]
pub enum SttProvider {
  Google,
  Local,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct SttConfig {
  pub selectedProvider: SttProvider,
  pub googleApiKey: Option<String>,
}

impl Default for SttConfig {
  fn default() -> Self {
    SttConfig {
      selectedProvider: SttProvider::Local,
      googleApiKey: None,
    }
  }
}

impl SttConfig {
  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    self.selectedProvider = match settings.selectedSTT.as_str() {
      "Google STT" => SttProvider::Google,
      _ => SttProvider::Local,
    };

    self.googleApiKey = if settings.googleGeminiApiKey.is_empty() {
      None
    } else {
      Some(settings.googleGeminiApiKey.clone())
    };
  }

  #[allow(non_snake_case)]
  pub fn getGoogleSttService(&self, logger: Logger) -> Option<GoogleSTTService> {
    self
      .googleApiKey
      .as_ref()
      .map(|key| GoogleSTTService::new(key.clone(), logger))
  }

  #[allow(non_snake_case)]
  pub fn getLocalSttService(
    &self,
    voiceConfig: &VoiceConfig,
    logger: Logger,
  ) -> Option<LocalSTTService> {
    #[cfg(not(feature = "vosk"))]
    {
      return None;
    }

    #[cfg(feature = "vosk")]
    {
      return LocalSTTService::new(voiceConfig.clone(), logger).ok();
    }
  }

  #[allow(non_snake_case)]
  pub fn getCurrentService(
    &self,
    voiceConfig: &VoiceConfig,
    logger: Logger,
  ) -> Option<Box<dyn SttServiceTrait>> {
    match self.selectedProvider {
      SttProvider::Google => self
        .getGoogleSttService(logger)
        .map(|s| Box::new(s) as Box<dyn SttServiceTrait>),
      SttProvider::Local => self
        .getLocalSttService(voiceConfig, logger)
        .map(|s| Box::new(s) as Box<dyn SttServiceTrait>),
    }
  }
}

impl SttServiceFactory for SttConfig {
  fn createService(&self, _logger: Logger) -> Option<Box<dyn SttServiceTrait>> {
    None
  }
}
