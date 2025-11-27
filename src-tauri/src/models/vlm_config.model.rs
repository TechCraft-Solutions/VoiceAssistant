/* sys lib */
use serde::{Deserialize, Serialize};

/* helpers */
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
#[allow(non_snake_case)]
pub struct VlmGoogleGeminiConfig {
  pub apiKey: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct VlmLmStudioConfig {
  pub address: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum VlmProvider {
  GoogleGemini,
  LmStudio,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct VlmConfig {
  pub selectedProvider: VlmProvider,
  pub googleGeminiConfig: Option<VlmGoogleGeminiConfig>,
  pub lmStudioConfig: Option<VlmLmStudioConfig>,
}

impl Default for VlmConfig {
  fn default() -> Self {
    VlmConfig {
      selectedProvider: VlmProvider::GoogleGemini,
      googleGeminiConfig: Some(VlmGoogleGeminiConfig {
        apiKey: String::new(),
      }),
      lmStudioConfig: Some(VlmLmStudioConfig {
        address: "http://127.0.0.1:1234".to_string(),
      }),
    }
  }
}

impl VlmConfig {
  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    let (selectedProvider, googleGeminiConfig, lmStudioConfig) = match settings.selectedVlm.as_str()
    {
      "Google Gemini" => (
        VlmProvider::GoogleGemini,
        if settings.googleGeminiApiKey.is_empty() {
          None
        } else {
          Some(VlmGoogleGeminiConfig {
            apiKey: settings.googleGeminiApiKey.clone(),
          })
        },
        self.lmStudioConfig.clone(),
      ),
      "LM Studio" => (
        VlmProvider::LmStudio,
        self.googleGeminiConfig.clone(),
        if settings.vlmLmStudioAddress.is_empty() {
          None
        } else {
          Some(VlmLmStudioConfig {
            address: settings.vlmLmStudioAddress.clone(),
          })
        },
      ),
      _ => (
        VlmProvider::GoogleGemini,
        if settings.googleGeminiApiKey.is_empty() {
          None
        } else {
          Some(VlmGoogleGeminiConfig {
            apiKey: settings.googleGeminiApiKey.clone(),
          })
        },
        self.lmStudioConfig.clone(),
      ),
    };

    self.selectedProvider = selectedProvider;
    self.googleGeminiConfig = googleGeminiConfig;
    self.lmStudioConfig = lmStudioConfig;
  }

  #[allow(non_snake_case)]
  pub fn getGoogleGeminiService(&self, logger: Logger) -> Option<Box<dyn VlmServiceTrait>> {
    self.googleGeminiConfig.as_ref().map(|config| {
      Box::new(VlmGoogleGeminiService::new(config.clone(), logger)) as Box<dyn VlmServiceTrait>
    })
  }

  #[allow(non_snake_case)]
  pub fn getLmStudioService(&self, logger: Logger) -> Option<Box<dyn VlmServiceTrait>> {
    self.lmStudioConfig.as_ref().map(|config| {
      Box::new(VlmLmStudioService::new(config.clone(), logger)) as Box<dyn VlmServiceTrait>
    })
  }

  #[allow(non_snake_case)]
  pub fn getCurrentService(&self, logger: Logger) -> Option<Box<dyn VlmServiceTrait>> {
    match self.selectedProvider {
      VlmProvider::GoogleGemini => self.getGoogleGeminiService(logger),
      VlmProvider::LmStudio => self.getLmStudioService(logger),
    }
  }
}

impl VlmServiceFactory for VlmConfig {
  fn createService(&self, logger: Logger) -> Option<Box<dyn VlmServiceTrait>> {
    self.getCurrentService(logger)
  }
}
