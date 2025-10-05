/* sys lib */
use std::sync::Arc;

/* helpers */
use crate::helpers::config_manager::ConfigManager;

/* models */
use crate::models::{response::Response, settings::SettingsModel};

/* services */
use crate::services::voice::VoiceService;

#[allow(non_snake_case)]
pub struct SettingsService {
  configManager: Arc<std::sync::Mutex<ConfigManager>>,
  voiceService: Arc<std::sync::Mutex<VoiceService>>,
}

impl SettingsService {
  #[allow(non_snake_case)]
  pub fn new(
    configManager: Arc<std::sync::Mutex<ConfigManager>>,
    voiceService: Arc<std::sync::Mutex<VoiceService>>,
  ) -> Self {
    Self {
      configManager,
      voiceService,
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
    let cm = self.configManager.lock().unwrap();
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
    let mut currentSettings = {
      let cm = self.configManager.lock().unwrap();
      cm.getSettings()
    };

    match key {
      "currentTheme" => currentSettings.currentTheme = value.to_string(),
      "selectedVoiceLanguage" => {
        currentSettings.selectedVoiceLanguage = value.to_string();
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
      "selectedAI" => currentSettings.selectedAI = value.to_string(),
      "googleGeminiApiKey" => currentSettings.googleGeminiApiKey = value.to_string(),
      "lmStudioAddress" => currentSettings.lmStudioAddress = value.to_string(),
      "ollamaAddress" => currentSettings.ollamaAddress = value.to_string(),
      "selectedTTS" => currentSettings.selectedTTS = value.to_string(),
      "googleTtsApiKey" => currentSettings.googleTtsApiKey = value.to_string(),
      "localTtsAddress" => currentSettings.localTtsAddress = value.to_string(),
      "characterAiTtsUserId" => currentSettings.characterAiTtsUserId = value.to_string(),
      "characterAiTtsCharacterId" => currentSettings.characterAiTtsCharacterId = value.to_string(),
      _ => return Response::error(format!("Unknown setting key: {}", key)),
    }

    self.saveSettings(currentSettings)
  }
}
