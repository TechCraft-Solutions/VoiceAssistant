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
  pub openAiApiKey: String,
  pub googleGeminiApiKey: String,
  pub anthropicApiKey: String,
  pub grokApiKey: String,
  pub deepseekApiKey: String,
  pub qwenApiKey: String,
  pub lmStudioAddress: String,
  pub vlmLmStudioAddress: String,
  pub ollamaAddress: String,
  pub selectedOllamaModel: String,
  pub localTtsAddress: String,
  pub localSttModels: Vec<SettingsLocalModel>,
  pub wakeWord: String,
  pub listeningTimeoutSeconds: u64,
  pub listenToAppAudio: bool,
  pub listeningMode: String,
  pub appAudioWhitelist: Vec<String>,
  pub characterWindowEnabled: bool,
  pub debugWindowEnabled: bool,
  pub tauriSttUseDevice: String,
}

impl Default for SettingsModel {
  fn default() -> Self {
    Self {
      currentTheme: "light".to_string(),
      selectedAI: "Google Gemini".to_string(),
      selectedVlm: "Google Gemini".to_string(),
      selectedTTS: "Google TTS".to_string(),
      selectedSTT: "Local STT".to_string(),
      selectedVoiceLanguage: "English".to_string(),
      openAiApiKey: "".to_string(),
      googleGeminiApiKey: "".to_string(),
      anthropicApiKey: "".to_string(),
      grokApiKey: "".to_string(),
      deepseekApiKey: "".to_string(),
      qwenApiKey: "".to_string(),
      lmStudioAddress: "http://127.0.0.1:1234".to_string(),
      vlmLmStudioAddress: "http://127.0.0.1:1234".to_string(),
      ollamaAddress: "http://127.0.0.1:11434".to_string(),
      selectedOllamaModel: "llama2".to_string(),
      localTtsAddress: "".to_string(),
      localSttModels: vec![],
      wakeWord: "ella".to_string(),
      listeningTimeoutSeconds: 30,
      listenToAppAudio: false,
      listeningMode: "microphone".to_string(),
      appAudioWhitelist: vec![],
      characterWindowEnabled: false,
      debugWindowEnabled: false,
      tauriSttUseDevice: "".to_string(),
    }
  }
}

#[allow(non_snake_case)]
impl SettingsModel {
  pub fn getKeys(&self) -> [&'static str; 26] {
    let keys = [
      "currentTheme",
      "selectedAI",
      "selectedVlm",
      "selectedTTS",
      "selectedSTT",
      "selectedVoiceLanguage",
      "openAiApiKey",
      "googleGeminiApiKey",
      "anthropicApiKey",
      "grokApiKey",
      "deepseekApiKey",
      "qwenApiKey",
      "lmStudioAddress",
      "vlmLmStudioAddress",
      "ollamaAddress",
      "selectedOllamaModel",
      "localTtsAddress",
      "localSttModels",
      "wakeWord",
      "listeningTimeoutSeconds",
      "listenToAppAudio",
      "listeningMode",
      "appAudioWhitelist",
      "characterWindowEnabled",
      "debugWindowEnabled",
      "tauriSttUseDevice",
    ];
    keys
  }
}
