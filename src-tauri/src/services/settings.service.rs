/* sys lib */
use std::sync::Arc;

/* helpers */
use crate::helpers::config_manager::ConfigManager;

/* models */
use crate::models::{response::Response, settings::SettingsModel};

/* services */
use crate::services::{tts::TtsService, voice::VoiceService};

#[allow(non_snake_case)]
pub struct SettingsService {
  configManager: Arc<std::sync::Mutex<ConfigManager>>,
  voiceService: Arc<std::sync::Mutex<VoiceService>>,
  ttsService: Arc<tokio::sync::Mutex<TtsService>>,
}

impl SettingsService {
  #[allow(non_snake_case)]
  pub fn new(
    configManager: Arc<std::sync::Mutex<ConfigManager>>,
    voiceService: Arc<std::sync::Mutex<VoiceService>>,
    ttsService: Arc<tokio::sync::Mutex<TtsService>>,
  ) -> Self {
    Self {
      configManager,
      voiceService,
      ttsService,
    }
  }

  #[allow(non_snake_case)]
  pub fn loadSettings(&self) -> Response {
    let cm = self.configManager.lock().unwrap();
    let settings = cm.getSettings();
    Response::success(
      "Settings loaded successfully".to_string(),
      serde_json::to_value(settings).unwrap(),
    )
  }

  #[allow(non_snake_case)]
  pub fn saveSettings(&mut self, settings: SettingsModel) -> Response {
    let mut cm = self.configManager.lock().unwrap();
    match cm.updateSettings(settings.clone()) {
      Ok(()) => Response::success(
        "Settings saved successfully".to_string(),
        serde_json::Value::Null,
      ),
      Err(e) => Response::error(format!("Failed to save settings: {}", e)),
    }
  }

  #[allow(non_snake_case)]
  pub fn updateSetting(&mut self, key: &str, value: &str) -> Response {
    let mut current_settings = {
      let mut cm = self.configManager.lock().unwrap();
      cm.getSettings()
    };

    match key {
      "currentTheme" => current_settings.currentTheme = value.to_string(),
      "selectedVoiceLanguage" => {
        current_settings.selectedVoiceLanguage = value.to_string();
        let lang = match value {
          "English" => Some(crate::models::voice_config::Language::English),
          "Russian" => Some(crate::models::voice_config::Language::Russian),
          _ => None,
        };
        if let Some(lang) = lang {
          let mut vr = self.voiceService.lock().unwrap();
          vr.setLanguage(lang).unwrap_or_else(|_| {});
        }
      }
      "selectedAI" => current_settings.selectedAI = value.to_string(),
      "googleGeminiApiKey" => current_settings.googleGeminiApiKey = value.to_string(),
      "lmStudioAddress" => current_settings.lmStudioAddress = value.to_string(),
      "ollamaAddress" => current_settings.ollamaAddress = value.to_string(),
      "selectedTTS" => current_settings.selectedTTS = value.to_string(),
      "googleTtsApiKey" => current_settings.googleTtsApiKey = value.to_string(),
      "localTtsAddress" => current_settings.localTtsAddress = value.to_string(),
      "characterAiTtsUserId" => current_settings.characterAiTtsUserId = value.to_string(),
      "characterAiTtsCharacterId" => current_settings.characterAiTtsCharacterId = value.to_string(),
      _ => return Response::error(format!("Unknown setting key: {}", key)),
    }

    self.saveSettings(current_settings)
  }
}
