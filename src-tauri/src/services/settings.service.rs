/* sys lib */
use std::sync::Arc;
use tauri::{async_runtime, AppHandle, Emitter};
use tokio::sync::Mutex as TokioMutex;

/* helpers */
use crate::helpers::file::FileHelper;

/* models */
use crate::models::{response::Response, settings::SettingsModel, voice_config::Language};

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
  pub fn saveSettings(&mut self, settings: SettingsModel) -> Response {
    let currentSettings = self.sharedSettings.lock().unwrap().clone();

    match FileHelper::saveSettingsToFile(&self.appHandle, &settings) {
      Ok(()) => {
        *self.sharedSettings.lock().unwrap() = settings.clone();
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
  pub fn updateServices(&mut self, settings: &SettingsModel, currentSettings: &SettingsModel) {
    let keys = settings.getKeys();
    let mut voiceConfigChanged = false;
    let mut languageChanged = false;
    let mut sttTypeChanged = false;

    if currentSettings.localSttModels != settings.localSttModels {
      voiceConfigChanged = true;
    }
    if currentSettings.selectedVoiceLanguage != settings.selectedVoiceLanguage {
      languageChanged = true;
    }
    if currentSettings.selectedSTT != settings.selectedSTT {
      sttTypeChanged = true;
    }

    for key in &keys {
      match *key {
        "currentTheme" => {}
        "selectedVoiceLanguage" => {
          if languageChanged {
            let value = &settings.selectedVoiceLanguage;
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
          if sttTypeChanged || voiceConfigChanged {
            let voiceConfig = settings.toVoiceConfig();
            let mut voiceServiceLock = self.voiceService.lock().unwrap();
            let _ = voiceServiceLock.updateVoiceConfig(&voiceConfig);
          }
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
          if voiceConfigChanged {
            let voiceConfig = settings.toVoiceConfig();
            let mut voiceServiceLock = self.voiceService.lock().unwrap();
            let _ = voiceServiceLock.updateVoiceConfig(&voiceConfig);
          }
        }
        "wakeWord" => {}
        "listeningTimeoutSeconds" => {}
        _ => {}
      }
    }
  }
}
