/* sys lib */
use serde::{Deserialize, Serialize};

/* models */
use crate::models::voice_config::{Language, LocalModel, STTType, VoiceConfig};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct SettingsLocalModel {
  pub language: String,
  pub path: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct SettingsModel {
  pub currentTheme: String,
  pub selectedAI: String,
  pub selectedTTS: String,
  pub selectedSTT: String,
  pub selectedVoiceLanguage: String,
  pub googleGeminiApiKey: String,
  pub lmStudioAddress: String,
  pub ollamaAddress: String,
  pub selectedOllamaModel: String,
  pub googleTtsApiKey: String,
  pub localTtsAddress: String,
  pub characterAiTtsUserToken: String,
  pub characterAiTtsCharacterId: String,
  pub localSttModels: Vec<SettingsLocalModel>,
  pub wakeWord: String,
  pub listeningTimeoutSeconds: u64,
}

impl Default for SettingsModel {
  fn default() -> Self {
    Self {
      currentTheme: "light".to_string(),
      selectedAI: "Google Gemini".to_string(),
      selectedTTS: "Google TTS".to_string(),
      selectedSTT: "Google STT".to_string(),
      selectedVoiceLanguage: "English".to_string(),
      googleGeminiApiKey: "".to_string(),
      lmStudioAddress: "http://127.0.0.1:1234".to_string(),
      ollamaAddress: "http://127.0.0.1:11434".to_string(),
      selectedOllamaModel: "llama2".to_string(),
      googleTtsApiKey: "".to_string(),
      localTtsAddress: "".to_string(),
      characterAiTtsUserToken: "".to_string(),
      characterAiTtsCharacterId: "".to_string(),
      localSttModels: vec![],
      wakeWord: "ella".to_string(),
      listeningTimeoutSeconds: 30,
    }
  }
}

impl SettingsModel {
  #[allow(non_snake_case)]
  pub fn toVoiceConfig(&self) -> VoiceConfig {
    let selectedSTT = match self.selectedSTT.as_str() {
      "Local STT" => STTType::Local,
      "Google STT" => STTType::Gemini,
      _ => STTType::Local,
    };
    let localModels = self
      .localSttModels
      .iter()
      .map(|lm| LocalModel {
        language: match lm.language.as_str() {
          "English" => Language::English,
          "Russian" => Language::Russian,
          _ => Language::English,
        },
        path: lm.path.clone(),
      })
      .collect();
    VoiceConfig {
      selectedSTT,
      localModels,
    }
  }

  #[allow(non_snake_case)]
  pub fn getKeys(&self) -> [&'static str; 16] {
    let keys = [
      "currentTheme",
      "selectedAI",
      "selectedTTS",
      "selectedSTT",
      "selectedVoiceLanguage",
      "googleGeminiApiKey",
      "lmStudioAddress",
      "ollamaAddress",
      "selectedOllamaModel",
      "googleTtsApiKey",
      "localTtsAddress",
      "characterAiTtsUserToken",
      "characterAiTtsCharacterId",
      "localSttModels",
      "wakeWord",
      "listeningTimeoutSeconds",
    ];
    keys
  }
}
