/* sys lib */
use serde::{Deserialize, Serialize};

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
  pub selectedVlm: String,
  pub selectedTTS: String,
  pub selectedSTT: String,
  pub selectedVoiceLanguage: String,
  pub googleGeminiApiKey: String,
  pub vlmGoogleGeminiApiKey: String,
  pub lmStudioAddress: String,
  pub vlmLmStudioAddress: String,
  pub ollamaAddress: String,
  pub selectedOllamaModel: String,
  pub googleTtsApiKey: String,
  pub localTtsAddress: String,
  pub characterAiTtsUserToken: String,
  pub characterAiTtsCharacterId: String,
  pub localSttModels: Vec<SettingsLocalModel>,
  pub wakeWord: String,
  pub listeningTimeoutSeconds: u64,
  pub listenToAppAudio: bool,
}

impl Default for SettingsModel {
  fn default() -> Self {
    Self {
      currentTheme: "light".to_string(),
      selectedAI: "Google Gemini".to_string(),
      selectedVlm: "Google Gemini".to_string(),
      selectedTTS: "Google TTS".to_string(),
      selectedSTT: "Google STT".to_string(),
      selectedVoiceLanguage: "English".to_string(),
      googleGeminiApiKey: "".to_string(),
      vlmGoogleGeminiApiKey: "".to_string(),
      lmStudioAddress: "http://127.0.0.1:1234".to_string(),
      vlmLmStudioAddress: "http://127.0.0.1:1234".to_string(),
      ollamaAddress: "http://127.0.0.1:11434".to_string(),
      selectedOllamaModel: "llama2".to_string(),
      googleTtsApiKey: "".to_string(),
      localTtsAddress: "".to_string(),
      characterAiTtsUserToken: "".to_string(),
      characterAiTtsCharacterId: "".to_string(),
      localSttModels: vec![],
      wakeWord: "ella".to_string(),
      listeningTimeoutSeconds: 30,
      listenToAppAudio: false,
    }
  }
}

impl SettingsModel {
  #[allow(non_snake_case)]
  pub fn getKeys(&self) -> [&'static str; 20] {
    let keys = [
      "currentTheme",
      "selectedAI",
      "selectedVlm",
      "selectedTTS",
      "selectedSTT",
      "selectedVoiceLanguage",
      "googleGeminiApiKey",
      "vlmGoogleGeminiApiKey",
      "lmStudioAddress",
      "vlmLmStudioAddress",
      "ollamaAddress",
      "selectedOllamaModel",
      "googleTtsApiKey",
      "localTtsAddress",
      "characterAiTtsUserToken",
      "characterAiTtsCharacterId",
      "localSttModels",
      "wakeWord",
      "listeningTimeoutSeconds",
      "listenToAppAudio",
    ];
    keys
  }
}
