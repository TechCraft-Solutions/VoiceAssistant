/* sys lib */
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

/* helpers */
use crate::helpers::debug_logger::Logger;

/* services */
use crate::services::{google_stt::GoogleSTTService, tauri_stt::TauriSttService};

#[cfg(feature = "vosk")]
use crate::services::local_stt::LocalSTTService;

/* traits */
use crate::traits::stt::{SttServiceFactory, SttServiceTrait};

/* models */
use crate::models::{settings::SettingsModel, voice_config::VoiceConfig};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Hash)]
pub enum SttProvider {
  Google,
  Local,
  TauriStt,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub struct SttConfig {
  pub selected_provider: SttProvider,
  pub google_api_key: Option<String>,
  pub tauri_stt_use_device: Option<String>,
}

impl Default for SttConfig {
  fn default() -> Self {
    SttConfig {
      selected_provider: SttProvider::Local,
      google_api_key: None,
      tauri_stt_use_device: None,
    }
  }
}

impl SttConfig {
  pub fn set_from_settings(&mut self, settings: &SettingsModel) {
    self.selected_provider = match settings.selected_stt.as_str() {
      "Google STT" => SttProvider::Google,
      "Tauri STT" => SttProvider::TauriStt,
      _ => SttProvider::Local,
    };

    self.google_api_key = if settings.google_gemini_api_key.is_empty() {
      None
    } else {
      Some(settings.google_gemini_api_key.clone())
    };

    self.tauri_stt_use_device = if settings.tauri_stt_use_device.is_empty() {
      None
    } else {
      Some(settings.tauri_stt_use_device.clone())
    };
  }

  pub fn get_google_stt_service(&self, logger: Logger) -> Option<GoogleSTTService> {
    self
      .google_api_key
      .as_ref()
      .map(|key| GoogleSTTService::new(key.clone(), logger))
  }

  pub fn get_local_stt_service(
    &self,
    voice_config: &VoiceConfig,
    logger: Logger,
  ) -> Option<Box<dyn SttServiceTrait>> {
    #[cfg(not(feature = "vosk"))]
    {
      let _ = (voice_config, logger);
      None
    }

    #[cfg(feature = "vosk")]
    {
      LocalSTTService::new(voice_config.clone(), logger)
        .ok()
        .map(|s| Box::new(s) as Box<dyn SttServiceTrait>)
    }
  }

  pub fn get_tauri_stt_service(
    &self,
    app_handle: AppHandle,
    logger: Logger,
  ) -> Option<TauriSttService> {
    Some(TauriSttService::new(
      app_handle,
      logger,
      self.tauri_stt_use_device.clone(),
    ))
  }

  pub fn get_current_service(
    &self,
    app_handle: AppHandle,
    voice_config: &VoiceConfig,
    logger: Logger,
  ) -> Option<Box<dyn SttServiceTrait>> {
    match self.selected_provider {
      SttProvider::Google => self
        .get_google_stt_service(logger)
        .map(|s| Box::new(s) as Box<dyn SttServiceTrait>),
      SttProvider::Local => self.get_local_stt_service(voice_config, logger),
      SttProvider::TauriStt => self
        .get_tauri_stt_service(app_handle, logger)
        .map(|s| Box::new(s) as Box<dyn SttServiceTrait>),
    }
  }
}

impl SttServiceFactory for SttConfig {
  fn create_service(&self, logger: Logger) -> Option<Box<dyn SttServiceTrait>> {
    self
      .get_google_stt_service(logger)
      .map(|s| Box::new(s) as Box<dyn SttServiceTrait>)
  }
}
