/* sys lib */
use serde::{Deserialize, Serialize};

/* helpers */
use crate::helpers::debug_logger::Logger;

/* models */
use crate::models::settings::SettingsModel;

/* services */
use crate::services::{google_tts::GoogleTtsService, local_tts::LocalTtsService};

/* traits */
use crate::traits::tts::{TtsServiceFactory, TtsServiceTrait};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub struct GoogleTtsConfig {
  pub api_key: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub struct LocalTtsConfig {
  pub model_path: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum TtsProvider {
  Google,
  Local,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub struct TtsConfig {
  pub selected_provider: TtsProvider,
  pub google_config: Option<GoogleTtsConfig>,
  pub local_config: Option<LocalTtsConfig>,
}

impl Default for TtsConfig {
  fn default() -> Self {
    TtsConfig {
      selected_provider: TtsProvider::Google,
      google_config: Some(GoogleTtsConfig {
        api_key: String::new(),
      }),
      local_config: Some(LocalTtsConfig {
        model_path:
          "/usr/share/piper-voices/en/en_US/hfc_female/medium/en_US-hfc_female-medium.onnx"
            .to_string(),
      }),
    }
  }
}

impl TtsConfig {
  pub fn set_from_settings(&mut self, settings: &SettingsModel) {
    let (selected_provider, google_config, local_config) = match settings.selected_tts.as_str() {
      "Google TTS" => (
        TtsProvider::Google,
        if settings.google_gemini_api_key.is_empty() {
          None
        } else {
          Some(GoogleTtsConfig {
            api_key: settings.google_gemini_api_key.clone(),
          })
        },
        self.local_config.clone(),
      ),
      "Local TTS" => (
        TtsProvider::Local,
        self.google_config.clone(),
        if settings.local_tts_address.is_empty() {
          None
        } else {
          Some(LocalTtsConfig {
            model_path: settings.local_tts_address.clone(),
          })
        },
      ),
      _ => (
        TtsProvider::Google,
        if settings.google_gemini_api_key.is_empty() {
          None
        } else {
          Some(GoogleTtsConfig {
            api_key: settings.google_gemini_api_key.clone(),
          })
        },
        self.local_config.clone(),
      ),
    };

    self.selected_provider = selected_provider;
    self.google_config = google_config;
    self.local_config = local_config;
  }

  pub fn get_google_tts_service_box(&self, logger: Logger) -> Option<Box<dyn TtsServiceTrait>> {
    self.google_config.as_ref().map(|config| {
      Box::new(GoogleTtsService::new(config.clone(), logger)) as Box<dyn TtsServiceTrait>
    })
  }

  pub fn get_local_tts_service_box(&self, logger: Logger) -> Option<Box<dyn TtsServiceTrait>> {
    self.local_config.as_ref().map(|config| {
      Box::new(LocalTtsService::new(config.clone(), logger)) as Box<dyn TtsServiceTrait>
    })
  }

  pub fn get_current_service(&self, logger: Logger) -> Option<Box<dyn TtsServiceTrait>> {
    match self.selected_provider {
      TtsProvider::Google => self.get_google_tts_service_box(logger),
      TtsProvider::Local => self.get_local_tts_service_box(logger),
    }
  }
}

impl TtsServiceFactory for TtsConfig {
  fn create_service(&self, logger: Logger) -> Option<Box<dyn TtsServiceTrait>> {
    self.get_current_service(logger)
  }
}
