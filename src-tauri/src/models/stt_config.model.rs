/* sys lib */
use serde::{Deserialize, Serialize};

/* services */
use crate::services::{google_stt::GoogleSTTService, local_stt::LocalSTTService};

/* traits */
use crate::traits::stt::{SttServiceFactory, SttServiceTrait};

/* models */
use crate::models::{settings::SettingsModel, voice_config::VoiceConfig};

#[derive(Debug, Serialize, Deserialize, Clone)]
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
  pub fn getGoogleSttService(&self) -> Option<GoogleSTTService> {
    self
      .googleApiKey
      .as_ref()
      .map(|key| GoogleSTTService::new(key.clone()))
  }

  #[allow(non_snake_case)]
  pub fn getLocalSttService(&self, voiceConfig: &VoiceConfig) -> Option<LocalSTTService> {
    LocalSTTService::new(voiceConfig).ok()
  }

  #[allow(non_snake_case)]
  pub fn getCurrentService(&self, voiceConfig: &VoiceConfig) -> Option<Box<dyn SttServiceTrait>> {
    match self.selectedProvider {
      SttProvider::Google => self
        .getGoogleSttService()
        .map(|s| Box::new(s) as Box<dyn SttServiceTrait>),
      SttProvider::Local => self
        .getLocalSttService(voiceConfig)
        .map(|s| Box::new(s) as Box<dyn SttServiceTrait>),
    }
  }
}

impl SttServiceFactory for SttConfig {
  fn createService(&self) -> Option<Box<dyn SttServiceTrait>> {
    // Note: This needs voiceConfig, so perhaps we need to modify the factory to take it.
    // For simplicity, assume local for now.
    None // TODO: Fix this
  }
}
