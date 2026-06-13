/* sys lib */
use serde::{Deserialize, Serialize};

/* helpers */
use crate::constants::DEFAULT_API_PORT;
use crate::helpers::debug_logger::Logger;

/* models */
use crate::models::settings::SettingsModel;

/* services */
use crate::services::{
  vlm_google_gemini::VlmGoogleGeminiService, vlm_lm_studio::VlmLmStudioService,
};

/* traits */
use crate::traits::vlm::{VlmServiceFactory, VlmServiceTrait};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub struct VlmGoogleGeminiConfig {
  pub api_key: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub struct VlmLmStudioConfig {
  pub address: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum VlmProvider {
  GoogleGemini,
  LmStudio,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub struct VlmConfig {
  pub selected_provider: VlmProvider,
  pub google_gemini_config: Option<VlmGoogleGeminiConfig>,
  pub lm_studio_config: Option<VlmLmStudioConfig>,
}

impl Default for VlmConfig {
  fn default() -> Self {
    VlmConfig {
      selected_provider: VlmProvider::GoogleGemini,
      google_gemini_config: Some(VlmGoogleGeminiConfig {
        api_key: String::new(),
      }),
      lm_studio_config: Some(VlmLmStudioConfig {
        address: format!("http://127.0.0.1:{}", DEFAULT_API_PORT),
      }),
    }
  }
}

impl VlmConfig {
  pub fn set_from_settings(&mut self, settings: &SettingsModel) {
    let (selected_provider, google_gemini_config, lm_studio_config) =
      match settings.selected_vlm.as_str() {
        "Google Gemini" => (
          VlmProvider::GoogleGemini,
          if settings.google_gemini_api_key.is_empty() {
            None
          } else {
            Some(VlmGoogleGeminiConfig {
              api_key: settings.google_gemini_api_key.clone(),
            })
          },
          self.lm_studio_config.clone(),
        ),
        "LM Studio" => (
          VlmProvider::LmStudio,
          self.google_gemini_config.clone(),
          if settings.vlm_lm_studio_address.is_empty() {
            None
          } else {
            Some(VlmLmStudioConfig {
              address: settings.vlm_lm_studio_address.clone(),
            })
          },
        ),
        _ => (
          VlmProvider::GoogleGemini,
          if settings.google_gemini_api_key.is_empty() {
            None
          } else {
            Some(VlmGoogleGeminiConfig {
              api_key: settings.google_gemini_api_key.clone(),
            })
          },
          self.lm_studio_config.clone(),
        ),
      };

    self.selected_provider = selected_provider;
    self.google_gemini_config = google_gemini_config;
    self.lm_studio_config = lm_studio_config;
  }

  pub fn get_google_gemini_service(&self, logger: Logger) -> Option<Box<dyn VlmServiceTrait>> {
    self.google_gemini_config.as_ref().map(|config| {
      Box::new(VlmGoogleGeminiService::new(config.clone(), logger)) as Box<dyn VlmServiceTrait>
    })
  }

  pub fn get_lm_studio_service(&self, logger: Logger) -> Option<Box<dyn VlmServiceTrait>> {
    self.lm_studio_config.as_ref().map(|config| {
      Box::new(VlmLmStudioService::new(config.clone(), logger)) as Box<dyn VlmServiceTrait>
    })
  }

  pub fn get_current_service(&self, logger: Logger) -> Option<Box<dyn VlmServiceTrait>> {
    match self.selected_provider {
      VlmProvider::GoogleGemini => self.get_google_gemini_service(logger),
      VlmProvider::LmStudio => self.get_lm_studio_service(logger),
    }
  }
}

impl VlmServiceFactory for VlmConfig {
  fn create_service(&self, logger: Logger) -> Option<Box<dyn VlmServiceTrait>> {
    self.get_current_service(logger)
  }
}
