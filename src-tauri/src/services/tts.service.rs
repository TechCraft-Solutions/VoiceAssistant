/* models */
use crate::models::tts_config::{TtsConfig, TtsProvider};

/* services */
use crate::services::{
  character_ai_tts::CharacterAiTtsService, google_tts::GoogleTtsService, local_tts::LocalTtsService,
};

#[allow(non_snake_case)]
pub struct TtsService {
  config: TtsConfig,
  characterAiService: Option<CharacterAiTtsService>,
  googleTtsService: Option<GoogleTtsService>,
  localTtsService: Option<LocalTtsService>,
}

impl TtsService {
  #[allow(non_snake_case)]
  pub fn new(config: TtsConfig) -> Self {
    let characterAiService = if let Some(charAiConfig) = config.characterAiConfig.clone() {
      Some(CharacterAiTtsService::new(charAiConfig))
    } else {
      None
    };

    let googleTtsService = if let Some(googleConfig) = config.googleConfig.clone() {
      Some(GoogleTtsService::new(googleConfig))
    } else {
      None
    };

    let localTtsService = if let Some(localConfig) = config.localConfig.clone() {
      Some(LocalTtsService::new(localConfig))
    } else {
      None
    };

    TtsService {
      config,
      characterAiService,
      googleTtsService,
      localTtsService,
    }
  }

  #[allow(non_snake_case)]
  pub async fn speak(&mut self, text: &str) -> Result<Vec<u8>, String> {
    match self.config.selectedProvider {
      TtsProvider::CharacterAi => {
        if let Some(service) = &self.characterAiService {
          service.textToSpeech(text).await
        } else {
          Err("Character AI TTS service not configured.".to_string())
        }
      }
      TtsProvider::Google => {
        if let Some(service) = &self.googleTtsService {
          service.textToSpeech(text).await
        } else {
          Err("Google TTS service not configured.".to_string())
        }
      }
      TtsProvider::Local => {
        if let Some(service) = &mut self.localTtsService {
          service.textToSpeech(text).await.map(|_| Vec::new())
        } else {
          Err("Local TTS service not configured.".to_string())
        }
      }
    }
  }

  #[allow(non_snake_case)]
  pub fn updateConfig(&mut self, newConfig: TtsConfig) {
    self.config = newConfig.clone();
    self.characterAiService = if let Some(charAiConfig) = newConfig.characterAiConfig.clone() {
      Some(CharacterAiTtsService::new(charAiConfig))
    } else {
      None
    };
    self.googleTtsService = if let Some(googleConfig) = newConfig.googleConfig.clone() {
      Some(GoogleTtsService::new(googleConfig))
    } else {
      None
    };
    self.localTtsService = if let Some(localConfig) = newConfig.localConfig.clone() {
      Some(LocalTtsService::new(localConfig))
    } else {
      None
    };
  }
}
