/* sys lib */
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use vosk::Model;

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
  English,
  Russian,
}

impl Default for Language {
  fn default() -> Self {
    Language::English
  }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct VoiceConfig {
  pub selectedLanguage: Language,
  pub englishModelPath: String,
  pub russianModelPath: String,
}

impl Default for VoiceConfig {
  fn default() -> Self {
    VoiceConfig {
      selectedLanguage: Language::English,
      englishModelPath: "../vosk_model/vosk-model-small-en-us-0.15".to_string(),
      russianModelPath: "../vosk_model/vosk-model-small-ru-0.22".to_string(),
    }
  }
}

impl VoiceConfig {
  #[allow(non_snake_case)]
  pub fn loadModel(&self, language: Language) -> Result<Arc<Model>, String> {
    match language {
      Language::English => {
        if let Some(model) = Model::new(&self.englishModelPath) {
          Ok(Arc::new(model))
        } else {
          Err(format!(
            "Failed to load English model from: {}",
            self.englishModelPath
          ))
        }
      }
      Language::Russian => {
        if let Some(model) = Model::new(&self.russianModelPath) {
          Ok(Arc::new(model))
        } else {
          Err(format!(
            "Failed to load Russian model from: {}",
            self.russianModelPath
          ))
        }
      }
    }
  }
}
