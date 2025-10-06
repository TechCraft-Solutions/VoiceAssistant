/* sys lib */
use std::sync::Arc;
use tauri::{async_runtime, AppHandle};
use tokio::sync::Mutex as TokioMutex;

/* helpers */
use crate::helpers::file::FileHelper;

/* models */
use crate::models::{response::Response, settings::SettingsModel};

/* services */
use crate::services::{tts::TtsService, voice::VoiceService};

#[allow(non_snake_case)]
pub struct SettingsService {
  appHandle: AppHandle,
  voiceService: Arc<std::sync::Mutex<VoiceService>>,
  ttsService: Arc<TokioMutex<TtsService>>,
}

impl SettingsService {
  #[allow(non_snake_case)]
  pub fn new(
    appHandle: AppHandle,
    voiceService: Arc<std::sync::Mutex<VoiceService>>,
    ttsService: Arc<TokioMutex<TtsService>>,
  ) -> Self {
    Self {
      appHandle,
      voiceService,
      ttsService,
    }
  }

  #[allow(non_snake_case)]
  pub fn loadSettings(&self) -> Response {
    let settings = FileHelper::loadSettingsFromFile(&self.appHandle).unwrap_or_default();
    Response::success(
      "Settings loaded successfully".to_string(),
      serde_json::to_value(settings).unwrap(),
    )
  }

  #[allow(non_snake_case)]
  pub fn saveSettings(&mut self, settings: SettingsModel) -> Response {
    match FileHelper::saveSettingsToFile(&self.appHandle, &settings) {
      Ok(()) => Response::success(
        "Settings saved successfully".to_string(),
        serde_json::Value::Null,
      ),
      Err(e) => Response::error(format!("Failed to save settings: {}", e)),
    }
  }

  #[allow(non_snake_case)]
  pub fn updateSetting(&mut self, key: &str, value: &str) -> Response {
    let mut currentSettings = FileHelper::loadSettingsFromFile(&self.appHandle).unwrap_or_default();

    match key {
      "currentTheme" => currentSettings.currentTheme = value.to_string(),
      "selectedVoiceLanguage" => {
        currentSettings.selectedVoiceLanguage = value.to_string();
        use crate::models::voice_config::Language;
        let lang = match value {
          "English" => Some(Language::English),
          "Russian" => Some(Language::Russian),
          _ => None,
        };
        if let Some(lang) = lang {
          let mut voiceServiceLock = self.voiceService.lock().unwrap();
          voiceServiceLock.setLanguage(lang).unwrap_or_else(|_| {});
        }
      }
      "selectedAI" => currentSettings.selectedAI = value.to_string(),
      "googleGeminiApiKey" => currentSettings.googleGeminiApiKey = value.to_string(),
      "lmStudioAddress" => currentSettings.lmStudioAddress = value.to_string(),
      "ollamaAddress" => currentSettings.ollamaAddress = value.to_string(),
      "selectedTTS"
      | "googleTtsApiKey"
      | "localTtsAddress"
      | "characterAiTtsUserId"
      | "characterAiTtsCharacterId" => {
        match key {
          "selectedTTS" => currentSettings.selectedTTS = value.to_string(),
          "googleTtsApiKey" => currentSettings.googleTtsApiKey = value.to_string(),
          "localTtsAddress" => currentSettings.localTtsAddress = value.to_string(),
          "characterAiTtsUserId" => currentSettings.characterAiTtsUserId = value.to_string(),
          "characterAiTtsCharacterId" => {
            currentSettings.characterAiTtsCharacterId = value.to_string()
          }
          _ => {}
        }
        let ttsServiceClone = self.ttsService.clone();
        let settingsClone = currentSettings.clone();
        async_runtime::spawn(async move {
          let mut ttsServiceLock = ttsServiceClone.lock().await;
          ttsServiceLock.setFromSettings(&settingsClone);
        });
      }
      "wakeWord" => {
        currentSettings.wakeWord = value.to_string();
        let mut voiceServiceLock = self.voiceService.lock().unwrap();
        voiceServiceLock.setFromSettings(&currentSettings);
      }
      "listeningTimeoutSeconds" => {
        if let Ok(seconds) = value.parse::<u64>() {
          currentSettings.listeningTimeoutSeconds = seconds;
          let mut voiceServiceLock = self.voiceService.lock().unwrap();
          voiceServiceLock.setFromSettings(&currentSettings);
        }
      }
      _ => return Response::error(format!("Unknown setting key: {}", key)),
    }

    self.saveSettings(currentSettings)
  }
}
