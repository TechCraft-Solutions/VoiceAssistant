/* sys lib */
use std::sync::Arc;
use tauri::{async_runtime, AppHandle, Emitter};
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
  voiceService: Arc<tokio::sync::Mutex<VoiceService>>,
  ttsService: Arc<TokioMutex<TtsService>>,
  aiService: Arc<TokioMutex<AiService>>,
  sharedSettings: Arc<TokioMutex<SettingsModel>>,
}

impl SettingsService {
  #[allow(non_snake_case)]
  pub fn new(
    appHandle: AppHandle,
    voiceService: Arc<tokio::sync::Mutex<VoiceService>>,
    ttsService: Arc<TokioMutex<TtsService>>,
    aiService: Arc<TokioMutex<AiService>>,
    sharedSettings: Arc<TokioMutex<SettingsModel>>,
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
  pub async fn loadSettings(&self) -> Response {
    let settings = FileHelper::loadSettingsFromFile(&self.appHandle).unwrap_or_default();
    let mut sharedSettingsLock = self.sharedSettings.lock().await;
    *sharedSettingsLock = settings.clone();
    let response = Response::success(
      "Settings loaded successfully".to_string(),
      serde_json::to_value(settings).unwrap(),
    );
    let _ = self
      .appHandle
      .emit("ResponseNotification", response.clone());
    response
  }

  #[allow(non_snake_case)]
  pub async fn saveSettings(&self, settings: SettingsModel) -> Response {
    let currentSettings = {
      let guard = self.sharedSettings.lock().await;
      guard.clone()
    };

    match FileHelper::saveSettingsToFile(&self.appHandle, &settings) {
      Ok(()) => {
        let mut sharedSettingsLock = self.sharedSettings.lock().await;
        *sharedSettingsLock = settings.clone();
        drop(sharedSettingsLock);
        self.updateServices(&settings, &currentSettings);
        let response = Response::success(
          "Settings saved successfully".to_string(),
          serde_json::Value::Null,
        );
        let _ = self
          .appHandle
          .emit("ResponseNotification", response.clone());
        response
      }
      Err(e) => {
        let response = Response::error(format!("Failed to save settings: {}", e));
        let _ = self
          .appHandle
          .emit("ResponseNotification", response.clone());
        response
      }
    }
  }

  #[allow(non_snake_case)]
  pub fn updateServices(&self, settings: &SettingsModel, _currentSettings: &SettingsModel) {
    let keys = settings.getKeys();

    for key in &keys {
      match *key {
        "currentTheme" => {}
        "selectedVoiceLanguage" => {
          let voiceServiceClone = self.voiceService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut voiceServiceLock = voiceServiceClone.lock().await;
            voiceServiceLock.setFromSettings(&settingsClone);
          });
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
          let voiceServiceClone = self.voiceService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut voiceServiceLock = voiceServiceClone.lock().await;
            voiceServiceLock.setFromSettings(&settingsClone);
          });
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
          let voiceServiceClone = self.voiceService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut voiceServiceLock = voiceServiceClone.lock().await;
            voiceServiceLock.setFromSettings(&settingsClone);
          });
        }
        "wakeWord" => {
          let voiceServiceClone = self.voiceService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut voiceServiceLock = voiceServiceClone.lock().await;
            voiceServiceLock.setFromSettings(&settingsClone);
          });
        }
        "listeningTimeoutSeconds" => {
          let voiceServiceClone = self.voiceService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut voiceServiceLock = voiceServiceClone.lock().await;
            voiceServiceLock.setFromSettings(&settingsClone);
          });
        }
        _ => {}
      }
    }
  }
}
