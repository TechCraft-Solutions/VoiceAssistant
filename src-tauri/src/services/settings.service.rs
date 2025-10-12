/* sys lib */
use std::sync::Arc;
use tauri::{async_runtime, AppHandle};
use tokio::sync::Mutex as TokioMutex;

/* helpers */
use crate::helpers::file::FileHelper;

/* models */
use crate::models::{response::Response, settings::SettingsModel};

/* services */
use crate::services::{ai::AiService, tts::TtsService, voice::VoiceService};

#[allow(non_snake_case)]
pub struct SettingsService {
  appHandle: AppHandle,
  voiceService: Arc<std::sync::Mutex<VoiceService>>,
  ttsService: Arc<TokioMutex<TtsService>>,
  aiService: Arc<TokioMutex<AiService>>,
  sharedSettings: Arc<std::sync::Mutex<SettingsModel>>,
}

impl SettingsService {
  #[allow(non_snake_case)]
  pub fn new(
    appHandle: AppHandle,
    voiceService: Arc<std::sync::Mutex<VoiceService>>,
    ttsService: Arc<TokioMutex<TtsService>>,
    aiService: Arc<TokioMutex<AiService>>,
    sharedSettings: Arc<std::sync::Mutex<SettingsModel>>,
  ) -> Self {
    Self {
      appHandle,
      voiceService,
      ttsService,
      aiService,
      sharedSettings,
    }
  }

  #[allow(non_snake_case)]
  pub fn loadSettings(&mut self) -> Response {
    let settings = FileHelper::loadSettingsFromFile(&self.appHandle).unwrap_or_default();
    *self.sharedSettings.lock().unwrap() = settings.clone();
    self.updateServices(&settings);
    Response::success(
      "Settings loaded successfully".to_string(),
      serde_json::to_value(settings).unwrap(),
    )
  }

  #[allow(non_snake_case)]
  pub fn saveSettings(&mut self, settings: SettingsModel) -> Response {
    match FileHelper::saveSettingsToFile(&self.appHandle, &settings) {
      Ok(()) => {
        *self.sharedSettings.lock().unwrap() = settings.clone();
        self.updateServices(&settings);
        Response::success(
          "Settings saved successfully".to_string(),
          serde_json::Value::Null,
        )
      }
      Err(e) => Response::error(format!("Failed to save settings: {}", e)),
    }
  }

  #[allow(non_snake_case)]
  pub fn updateServices(&mut self, settings: &SettingsModel) {
    let keys = settings.getKeys();

    for key in &keys {
      match *key {
        "currentTheme" => {}
        "selectedVoiceLanguage" => {
          let value = &settings.selectedVoiceLanguage;
          use crate::models::voice_config::Language;
          let lang = match value.as_str() {
            "English" => Some(Language::English),
            "Russian" => Some(Language::Russian),
            _ => None,
          };
          if let Some(lang) = lang {
            let mut voiceServiceLock = self.voiceService.lock().unwrap();
            voiceServiceLock.setLanguage(lang).unwrap_or_else(|_| {});
          }
        }
        "selectedAI" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "googleGeminiApiKey" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "lmStudioAddress" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "ollamaAddress" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "selectedTTS" => {
          let ttsServiceClone = self.ttsService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut ttsServiceLock = ttsServiceClone.lock().await;
            ttsServiceLock.setFromSettings(&settingsClone);
          });
        }
        "selectedSTT" => {
          let voiceConfig = settings.toVoiceConfig();
          let mut voiceServiceLock = self.voiceService.lock().unwrap();
          let _ = voiceServiceLock.updateVoiceConfig(&voiceConfig);
        }
        "googleTtsApiKey" => {
          let ttsServiceClone = self.ttsService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut ttsServiceLock = ttsServiceClone.lock().await;
            ttsServiceLock.setFromSettings(&settingsClone);
          });
        }
        "localTtsAddress" => {
          let ttsServiceClone = self.ttsService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut ttsServiceLock = ttsServiceClone.lock().await;
            ttsServiceLock.setFromSettings(&settingsClone);
          });
        }
        "characterAiTtsUserToken" => {
          let ttsServiceClone = self.ttsService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut ttsServiceLock = ttsServiceClone.lock().await;
            ttsServiceLock.setFromSettings(&settingsClone);
          });
        }
        "characterAiTtsCharacterId" => {
          let ttsServiceClone = self.ttsService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut ttsServiceLock = ttsServiceClone.lock().await;
            ttsServiceLock.setFromSettings(&settingsClone);
          });
        }
        "localSttModels" => {
          let voiceConfig = settings.toVoiceConfig();
          let mut voiceServiceLock = self.voiceService.lock().unwrap();
          let _ = voiceServiceLock.updateVoiceConfig(&voiceConfig);
        }
        "wakeWord" => {}
        "listeningTimeoutSeconds" => {}
        _ => {}
      }
    }
  }
}
