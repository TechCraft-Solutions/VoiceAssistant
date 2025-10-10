/* sys lib */
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[allow(non_snake_case)]
pub struct SettingsModel {
  pub currentTheme: String,
  pub selectedAI: String,
  pub selectedTTS: String,
  pub googleGeminiApiKey: String,
  pub lmStudioAddress: String,
  pub ollamaAddress: String,
  pub selectedOllamaModel: String,
  pub googleTtsApiKey: String,
  pub localTtsAddress: String,
  pub characterAiTtsUserToken: String,
  pub characterAiTtsCharacterId: String,
  pub selectedVoiceLanguage: String,
  pub wakeWord: String,
  pub listeningTimeoutSeconds: u64,
}

impl Default for SettingsModel {
  fn default() -> Self {
    Self {
      currentTheme: "light".to_string(),
      selectedAI: "Google Gemini".to_string(),
      selectedTTS: "Google TTS".to_string(),
      googleGeminiApiKey: "".to_string(),
      lmStudioAddress: "http://127.0.0.1:1234".to_string(),
      ollamaAddress: "http://127.0.0.1:11434".to_string(),
      selectedOllamaModel: "llama2".to_string(),
      googleTtsApiKey: "".to_string(),
      localTtsAddress: "".to_string(),
      characterAiTtsUserToken: "".to_string(),
      characterAiTtsCharacterId: "".to_string(),
      selectedVoiceLanguage: "English".to_string(),
      wakeWord: "ella".to_string(),
      listeningTimeoutSeconds: 30,
    }
  }
}

impl SettingsModel {
  #[allow(non_snake_case)]
  pub fn getKeys(&self) -> [&'static str; 14] {
    let keys = [
      "currentTheme",
      "selectedVoiceLanguage",
      "selectedAI",
      "googleGeminiApiKey",
      "lmStudioAddress",
      "ollamaAddress",
      "selectedOllamaModel",
      "selectedTTS",
      "googleTtsApiKey",
      "localTtsAddress",
      "characterAiTtsUserToken",
      "characterAiTtsCharacterId",
      "wakeWord",
      "listeningTimeoutSeconds",
    ];

    return keys;
  }
}
