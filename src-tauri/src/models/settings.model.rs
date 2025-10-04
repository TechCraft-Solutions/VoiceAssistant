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
  pub googleTtsApiKey: String,
  pub localTtsAddress: String,
  pub characterAiTtsUserId: String,
  pub characterAiTtsCharacterId: String,
  pub selectedVoiceLanguage: String,
}

impl Default for SettingsModel {
  fn default() -> Self {
    Self {
      currentTheme: "light".to_string(),
      selectedAI: "Google Gemini".to_string(),
      selectedTTS: "Google TTS".to_string(),
      googleGeminiApiKey: "".to_string(),
      lmStudioAddress: "".to_string(),
      ollamaAddress: "".to_string(),
      googleTtsApiKey: "".to_string(),
      localTtsAddress: "".to_string(),
      characterAiTtsUserId: "".to_string(),
      characterAiTtsCharacterId: "".to_string(),
      selectedVoiceLanguage: "English".to_string(),
    }
  }
}
