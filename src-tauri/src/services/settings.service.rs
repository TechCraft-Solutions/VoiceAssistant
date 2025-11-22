/* sys lib */
use std::sync::Arc;
use tauri::{async_runtime, AppHandle, Emitter};
use tokio::sync::Mutex as TokioMutex;

/* helpers */
use crate::helpers::file::FileHelper;

/* models */
use crate::models::{
  response::{Response, Status},
  settings::SettingsModel,
};

/* services */
use crate::services::{ai::AiService, tts::TtsService, vlm::VlmService, voice::VoiceService};

/* routes */
use crate::routes::character_window::{
  createCharacterWindow, hideCharacterWindow, showCharacterWindow,
};

#[allow(non_snake_case)]
pub struct SettingsService {
  appHandle: AppHandle,
  voiceService: Arc<tokio::sync::Mutex<VoiceService>>,
  ttsService: Arc<TokioMutex<TtsService>>,
  aiService: Arc<TokioMutex<AiService>>,
  vlmService: Arc<TokioMutex<VlmService>>,
  sharedSettings: Arc<TokioMutex<SettingsModel>>,
}

impl SettingsService {
  #[allow(non_snake_case)]
  pub fn new(
    appHandle: AppHandle,
    voiceService: Arc<tokio::sync::Mutex<VoiceService>>,
    ttsService: Arc<TokioMutex<TtsService>>,
    aiService: Arc<TokioMutex<AiService>>,
    vlmService: Arc<TokioMutex<VlmService>>,
    sharedSettings: Arc<TokioMutex<SettingsModel>>,
  ) -> Self {
    Self {
      appHandle,
      voiceService,
      ttsService,
      aiService,
      vlmService,
      sharedSettings,
    }
  }

  #[allow(non_snake_case)]
  pub async fn loadSettings(&self) -> Response<SettingsModel> {
    let settings = FileHelper::loadSettingsFromFile(&self.appHandle).unwrap_or_default();
    let mut sharedSettingsLock = self.sharedSettings.lock().await;
    *sharedSettingsLock = settings.clone();
    let response = Response::success("Settings loaded successfully".to_string(), settings);
    let _ = self
      .appHandle
      .emit("ResponseNotification", response.clone());
    response
  }

  #[allow(non_snake_case)]
  pub async fn saveSettings(&self, settings: SettingsModel) -> Response<()> {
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
        let response = Response::success("Settings saved successfully".to_string(), ());
        let _ = self
          .appHandle
          .emit("ResponseNotification", response.clone());
        response
      }
      Err(e) => {
        let response = Response::new(Status::Error, format!("Failed to save settings: {}", e), ());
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
          let mut voiceServiceLock = self.voiceService.try_lock().unwrap();
          voiceServiceLock.setFromSettings(settings);
        }
        "selectedAI" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "openAiApiKey" => {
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
        "anthropicApiKey" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "grokApiKey" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "deepseekApiKey" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "qwenApiKey" => {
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
          let mut voiceServiceLock = self.voiceService.try_lock().unwrap();
          voiceServiceLock.setFromSettings(settings);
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
          let mut voiceServiceLock = self.voiceService.try_lock().unwrap();
          voiceServiceLock.setFromSettings(settings);
        }
        "wakeWord" => {
          let mut voiceServiceLock = self.voiceService.try_lock().unwrap();
          voiceServiceLock.setFromSettings(settings);
        }
        "listeningTimeoutSeconds" => {
          let mut voiceServiceLock = self.voiceService.try_lock().unwrap();
          voiceServiceLock.setFromSettings(settings);
        }
        "selectedVlm" => {
          let vlmServiceClone = self.vlmService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut vlmServiceLock = vlmServiceClone.lock().await;
            vlmServiceLock.setFromSettings(&settingsClone);
          });
        }
        "vlmGoogleGeminiApiKey" => {
          let vlmServiceClone = self.vlmService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut vlmServiceLock = vlmServiceClone.lock().await;
            vlmServiceLock.setFromSettings(&settingsClone);
          });
        }
        "vlmLmStudioAddress" => {
          let vlmServiceClone = self.vlmService.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            let mut vlmServiceLock = vlmServiceClone.lock().await;
            vlmServiceLock.setFromSettings(&settingsClone);
          });
        }
        "showCharacterWindow" => {
          let appHandle = self.appHandle.clone();
          let settingsClone = settings.clone();
          async_runtime::spawn(async move {
            if settingsClone.showCharacterWindow {
              if let Err(e) = createCharacterWindow(appHandle.clone()).await {
                println!("Failed to create character window: {}", e);
              } else {
                if let Err(e) = showCharacterWindow().await {
                  println!("Failed to show character window: {}", e);
                }
              }
            } else {
              if let Err(e) = hideCharacterWindow().await {
                println!("Failed to hide character window: {}", e);
              }
            }
          });
        }
        _ => {}
      }
    }
  }
}
