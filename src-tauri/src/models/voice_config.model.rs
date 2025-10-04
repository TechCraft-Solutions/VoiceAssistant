/* sys lib */
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Hash)]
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
