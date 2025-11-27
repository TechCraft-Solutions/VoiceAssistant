/* sys lib */
use serde::{Deserialize, Serialize};

/* helpers */
use crate::helpers::debug_logger::Logger;

/* models */
use crate::models::settings::SettingsModel;

/* services */
use crate::services::{
  character_ai_tts::CharacterAiTtsService, google_tts::GoogleTtsService, local_tts::LocalTtsService,
};

/* traits */
use crate::traits::tts::{TtsServiceFactory, TtsServiceTrait};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct CharacterAiConfig {
  pub userToken: String,
  pub characterId: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct GoogleTtsConfig {
  pub apiKey: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct LocalTtsConfig {
  pub modelPath: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum TtsProvider {
  Google,
  Local,
  CharacterAi,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct TtsConfig {
  pub selectedProvider: TtsProvider,
  pub googleConfig: Option<GoogleTtsConfig>,
  pub localConfig: Option<LocalTtsConfig>,
  pub characterAiConfig: Option<CharacterAiConfig>,
}

impl Default for TtsConfig {
  fn default() -> Self {
    TtsConfig {
      selectedProvider: TtsProvider::Google,
      googleConfig: Some(GoogleTtsConfig {
        apiKey: String::new(),
      }),
      localConfig: Some(LocalTtsConfig {
        modelPath:
          "/usr/share/piper-voices/en/en_US/hfc_female/medium/en_US-hfc_female-medium.onnx"
            .to_string(),
      }),
      characterAiConfig: Some(CharacterAiConfig {
        userToken: String::new(),
        characterId: String::new(),
      }),
    }
  }
}

impl TtsConfig {
  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    let (selectedProvider, googleConfig, localConfig, characterAiConfig) =
      match settings.selectedTTS.as_str() {
        "Google TTS" => (
          TtsProvider::Google,
          if settings.googleGeminiApiKey.is_empty() {
            None
          } else {
            Some(GoogleTtsConfig {
              apiKey: settings.googleGeminiApiKey.clone(),
            })
          },
          self.localConfig.clone(),
          self.characterAiConfig.clone(),
        ),
        "Local TTS" => (
          TtsProvider::Local,
          self.googleConfig.clone(),
          if settings.localTtsAddress.is_empty() {
            None
          } else {
            Some(LocalTtsConfig {
              modelPath: settings.localTtsAddress.clone(),
            })
          },
          self.characterAiConfig.clone(),
        ),
        "Character AI" => (
          TtsProvider::CharacterAi,
          self.googleConfig.clone(),
          self.localConfig.clone(),
          if settings.characterAiTtsUserToken.is_empty()
            || settings.characterAiTtsCharacterId.is_empty()
          {
            None
          } else {
            Some(CharacterAiConfig {
              userToken: settings.characterAiTtsUserToken.clone(),
              characterId: settings.characterAiTtsCharacterId.clone(),
            })
          },
        ),
        _ => (
          TtsProvider::Google,
          if settings.googleGeminiApiKey.is_empty() {
            None
          } else {
            Some(GoogleTtsConfig {
              apiKey: settings.googleGeminiApiKey.clone(),
            })
          },
          self.localConfig.clone(),
          self.characterAiConfig.clone(),
        ),
      };

    self.selectedProvider = selectedProvider;
    self.googleConfig = googleConfig;
    self.localConfig = localConfig;
    self.characterAiConfig = characterAiConfig;
  }

  #[allow(non_snake_case)]
  pub fn getCharacterAiServiceBox(&self, logger: Logger) -> Option<Box<dyn TtsServiceTrait>> {
    self.characterAiConfig.as_ref().map(|config| {
      Box::new(CharacterAiTtsService::new(config.clone(), logger)) as Box<dyn TtsServiceTrait>
    })
  }

  #[allow(non_snake_case)]
  pub fn getGoogleTtsServiceBox(&self, logger: Logger) -> Option<Box<dyn TtsServiceTrait>> {
    self.googleConfig.as_ref().map(|config| {
      Box::new(GoogleTtsService::new(config.clone(), logger)) as Box<dyn TtsServiceTrait>
    })
  }

  #[allow(non_snake_case)]
  pub fn getLocalTtsServiceBox(&self, logger: Logger) -> Option<Box<dyn TtsServiceTrait>> {
    self.localConfig.as_ref().map(|config| {
      Box::new(LocalTtsService::new(config.clone(), logger)) as Box<dyn TtsServiceTrait>
    })
  }

  #[allow(non_snake_case)]
  pub fn getCurrentService(&self, logger: Logger) -> Option<Box<dyn TtsServiceTrait>> {
    match self.selectedProvider {
      TtsProvider::Google => self.getGoogleTtsServiceBox(logger),
      TtsProvider::Local => self.getLocalTtsServiceBox(logger),
      TtsProvider::CharacterAi => self.getCharacterAiServiceBox(logger),
    }
  }
}

impl TtsServiceFactory for TtsConfig {
  fn createService(&self, logger: Logger) -> Option<Box<dyn TtsServiceTrait>> {
    self.getCurrentService(logger)
  }
}
