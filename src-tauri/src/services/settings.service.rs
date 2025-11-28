/* sys lib */
use std::sync::Arc;
use tauri::{async_runtime, AppHandle, Emitter, Manager};
use tokio::sync::Mutex as TokioMutex;

/* helpers */
use crate::helpers::{debug_logger::Logger, file::FileHelper};

/* models */
use crate::models::{
  response::{Response, Status},
  settings::SettingsModel,
};

/* services */
use crate::services::{ai::AiService, tts::TtsService, vlm::VlmService, voice::VoiceService};

#[allow(non_snake_case)]
pub struct SettingsService {
  appHandle: AppHandle,
  voiceService: Arc<tokio::sync::Mutex<VoiceService>>,
  ttsService: Arc<TokioMutex<TtsService>>,
  aiService: Arc<TokioMutex<AiService>>,
  vlmService: Arc<TokioMutex<VlmService>>,
  sharedSettings: Arc<TokioMutex<SettingsModel>>,
  logger: Logger,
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
    logger: Logger,
  ) -> Self {
    Self {
      appHandle,
      voiceService,
      ttsService,
      aiService,
      vlmService,
      sharedSettings,
      logger: logger,
    }
  }

  #[allow(non_snake_case)]
  pub async fn loadSettings(&self) -> Response<SettingsModel> {
    self
      .logger
      .debug("Service: Starting to load settings from file system");

    let settings = FileHelper::loadSettingsFromFile(&self.appHandle).unwrap_or_default();

    self.logger.debug(&format!(
      "Service: Loaded settings from file with theme: {}",
      settings.currentTheme
    ));

    let mut sharedSettingsLock = self.sharedSettings.lock().await;
    *sharedSettingsLock = settings.clone();

    self.logger.success(&format!(
      "Service: Settings loaded successfully and stored in shared memory with theme: {}",
      settings.currentTheme
    ));

    let response = Response::success("Settings loaded successfully".to_string(), settings);
    let _ = self
      .appHandle
      .emit("ResponseNotification", response.clone());
    response
  }

  #[allow(non_snake_case)]
  pub async fn saveSettings(&self, settings: SettingsModel) -> Response<()> {
    self.logger.debug(&format!(
      "Service: Starting to save settings with theme: {}",
      settings.currentTheme
    ));

    let currentSettings = {
      let guard = self.sharedSettings.lock().await;
      guard.clone()
    };

    match FileHelper::saveSettingsToFile(&self.appHandle, &settings) {
      Ok(()) => {
        self
          .logger
          .debug("Service: Settings saved to file system successfully");

        let mut sharedSettingsLock = self.sharedSettings.lock().await;
        *sharedSettingsLock = settings.clone();
        drop(sharedSettingsLock);

        self
          .logger
          .debug("Service: Updating services with new settings");

        self.updateServices(&settings, &currentSettings);

        self.logger.success(&format!(
          "Service: Settings saved successfully with theme: {} and all services updated",
          settings.currentTheme
        ));

        let response = Response::success("Settings saved successfully".to_string(), ());
        let _ = self
          .appHandle
          .emit("ResponseNotification", response.clone());
        response
      }
      Err(e) => {
        self.logger.error(&format!(
          "Service: Failed to save settings to file system: {}",
          e
        ));
        let response = Response::new(Status::Error, format!("Failed to save settings: {}", e), ());
        let _ = self
          .appHandle
          .emit("ResponseNotification", response.clone());
        response
      }
    }
  }

  #[allow(non_snake_case)]
  pub fn updateServices(&self, settings: &SettingsModel, currentSettings: &SettingsModel) {
    let keys = settings.getKeys();

    for key in &keys {
      let valueChanged = match *key {
        "currentTheme" => settings.currentTheme != currentSettings.currentTheme,
        "selectedAI" => settings.selectedAI != currentSettings.selectedAI,
        "selectedVlm" => settings.selectedVlm != currentSettings.selectedVlm,
        "selectedTTS" => settings.selectedTTS != currentSettings.selectedTTS,
        "selectedSTT" => settings.selectedSTT != currentSettings.selectedSTT,
        "selectedVoiceLanguage" => {
          settings.selectedVoiceLanguage != currentSettings.selectedVoiceLanguage
        }
        "openAiApiKey" => settings.openAiApiKey != currentSettings.openAiApiKey,
        "googleGeminiApiKey" => settings.googleGeminiApiKey != currentSettings.googleGeminiApiKey,
        "anthropicApiKey" => settings.anthropicApiKey != currentSettings.anthropicApiKey,
        "grokApiKey" => settings.grokApiKey != currentSettings.grokApiKey,
        "deepseekApiKey" => settings.deepseekApiKey != currentSettings.deepseekApiKey,
        "qwenApiKey" => settings.qwenApiKey != currentSettings.qwenApiKey,
        "lmStudioAddress" => settings.lmStudioAddress != currentSettings.lmStudioAddress,
        "vlmLmStudioAddress" => settings.vlmLmStudioAddress != currentSettings.vlmLmStudioAddress,
        "ollamaAddress" => settings.ollamaAddress != currentSettings.ollamaAddress,
        "selectedOllamaModel" => {
          settings.selectedOllamaModel != currentSettings.selectedOllamaModel
        }
        "localTtsAddress" => settings.localTtsAddress != currentSettings.localTtsAddress,
        "characterAiTtsUserToken" => {
          settings.characterAiTtsUserToken != currentSettings.characterAiTtsUserToken
        }
        "characterAiTtsCharacterId" => {
          settings.characterAiTtsCharacterId != currentSettings.characterAiTtsCharacterId
        }
        "localSttModels" => settings.localSttModels != currentSettings.localSttModels,
        "wakeWord" => settings.wakeWord != currentSettings.wakeWord,
        "listeningTimeoutSeconds" => {
          settings.listeningTimeoutSeconds != currentSettings.listeningTimeoutSeconds
        }
        "listenToAppAudio" => settings.listenToAppAudio != currentSettings.listenToAppAudio,
        "debugWindowEnabled" => settings.debugWindowEnabled != currentSettings.debugWindowEnabled,
        _ => true,
      };

      if valueChanged {
        self
          .logger
          .info(&format!("Service: Detected change in {} setting", key));
      }

      match *key {
        "currentTheme" => {
          let loggerClone = self.logger.clone();
          let theme = settings.currentTheme.clone();
          let oldTheme = currentSettings.currentTheme.clone();
          async_runtime::spawn(async move {
            loggerClone.info(&format!(
              "Service: Theme changed from '{}' to '{}'",
              oldTheme, theme
            ));
          });
        }
        "selectedVoiceLanguage" => {
          if valueChanged {
            self.logger.debug(&format!(
              "Service: Updating voice service with new language setting from '{}' to '{}'",
              currentSettings.selectedVoiceLanguage, settings.selectedVoiceLanguage
            ));
          }
          let mut voiceServiceLock = self.voiceService.try_lock().unwrap();
          voiceServiceLock.setFromSettings(settings);
        }
        "selectedAI" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          let loggerClone = self.logger.clone();
          let oldValue = currentSettings.selectedAI.clone();
          let newValue = settings.selectedAI.clone();
          async_runtime::spawn(async move {
            if valueChanged {
              loggerClone.debug(&format!(
                "Service: Updating AI service with new AI selection from '{}' to '{}'",
                oldValue, newValue
              ));
            }

            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "openAiApiKey" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          let loggerClone = self.logger.clone();
          let hasOldValue = !currentSettings.openAiApiKey.is_empty();
          let hasNewValue = !settings.openAiApiKey.is_empty();
          async_runtime::spawn(async move {
            if valueChanged {
              let status = if !hasOldValue && hasNewValue {
                "added"
              } else if hasOldValue && !hasNewValue {
                "removed"
              } else {
                "updated"
              };
              loggerClone.debug(&format!(
                "Service: OpenAI API key {} for AI service",
                status
              ));
            }

            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "anthropicApiKey" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          let loggerClone = self.logger.clone();
          let hasOldValue = !currentSettings.anthropicApiKey.is_empty();
          let hasNewValue = !settings.anthropicApiKey.is_empty();
          async_runtime::spawn(async move {
            if valueChanged {
              let status = if !hasOldValue && hasNewValue {
                "added"
              } else if hasOldValue && !hasNewValue {
                "removed"
              } else {
                "updated"
              };
              loggerClone.debug(&format!(
                "Service: Anthropic API key {} for AI service",
                status
              ));
            }

            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "googleGeminiApiKey" => {
          let aiServiceClone = self.aiService.clone();
          let ttsServiceClone = self.ttsService.clone();
          let vlmServiceClone = self.vlmService.clone();
          let settingsClone = settings.clone();
          let loggerClone = self.logger.clone();
          let hasOldValue = !currentSettings.googleGeminiApiKey.is_empty();
          let hasNewValue = !settings.googleGeminiApiKey.is_empty();
          async_runtime::spawn(async move {
            if valueChanged {
              let status = if !hasOldValue && hasNewValue {
                "added"
              } else if hasOldValue && !hasNewValue {
                "removed"
              } else {
                "updated"
              };
              loggerClone.debug(&format!(
                "Service: Google Gemini API key {} for AI, TTS, and VLM services",
                status
              ));
            }

            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);

            let mut ttsServiceLock = ttsServiceClone.lock().await;
            ttsServiceLock.setFromSettings(&settingsClone);

            let mut vlmServiceLock = vlmServiceClone.lock().await;
            vlmServiceLock.setFromSettings(&settingsClone);
          });
        }
        "grokApiKey" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          let loggerClone = self.logger.clone();
          let hasOldValue = !currentSettings.grokApiKey.is_empty();
          let hasNewValue = !settings.grokApiKey.is_empty();
          async_runtime::spawn(async move {
            if valueChanged {
              let status = if !hasOldValue && hasNewValue {
                "added"
              } else if hasOldValue && !hasNewValue {
                "removed"
              } else {
                "updated"
              };
              loggerClone.debug(&format!("Service: Grok API key {} for AI service", status));
            }

            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "deepseekApiKey" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          let loggerClone = self.logger.clone();
          let hasOldValue = !currentSettings.deepseekApiKey.is_empty();
          let hasNewValue = !settings.deepseekApiKey.is_empty();
          async_runtime::spawn(async move {
            if valueChanged {
              let status = if !hasOldValue && hasNewValue {
                "added"
              } else if hasOldValue && !hasNewValue {
                "removed"
              } else {
                "updated"
              };
              loggerClone.debug(&format!(
                "Service: Deepseek API key {} for AI service",
                status
              ));
            }

            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "qwenApiKey" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          let loggerClone = self.logger.clone();
          let hasOldValue = !currentSettings.qwenApiKey.is_empty();
          let hasNewValue = !settings.qwenApiKey.is_empty();
          async_runtime::spawn(async move {
            if valueChanged {
              let status = if !hasOldValue && hasNewValue {
                "added"
              } else if hasOldValue && !hasNewValue {
                "removed"
              } else {
                "updated"
              };
              loggerClone.debug(&format!("Service: Qwen API key {} for AI service", status));
            }

            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "lmStudioAddress" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          let loggerClone = self.logger.clone();
          let oldValue = currentSettings.lmStudioAddress.clone();
          let newValue = settings.lmStudioAddress.clone();
          async_runtime::spawn(async move {
            if valueChanged {
              loggerClone.debug(&format!(
                "Service: LM Studio address changed from '{}' to '{}'",
                oldValue, newValue
              ));
            }

            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "ollamaAddress" => {
          let aiServiceClone = self.aiService.clone();
          let settingsClone = settings.clone();
          let loggerClone = self.logger.clone();
          let oldValue = currentSettings.ollamaAddress.clone();
          let newValue = settings.ollamaAddress.clone();
          async_runtime::spawn(async move {
            if valueChanged {
              loggerClone.debug(&format!(
                "Service: Ollama address changed from '{}' to '{}'",
                oldValue, newValue
              ));
            }

            let mut aiServiceLock = aiServiceClone.lock().await;
            aiServiceLock.setFromSettings(&settingsClone);
          });
        }
        "selectedTTS" => {
          let ttsServiceClone = self.ttsService.clone();
          let settingsClone = settings.clone();
          let loggerClone = self.logger.clone();
          let oldValue = currentSettings.selectedTTS.clone();
          let newValue = settings.selectedTTS.clone();
          async_runtime::spawn(async move {
            if valueChanged {
              loggerClone.debug(&format!(
                "Service: Updating TTS service with new TTS selection from '{}' to '{}'",
                oldValue, newValue
              ));
            }

            let mut ttsServiceLock = ttsServiceClone.lock().await;
            ttsServiceLock.setFromSettings(&settingsClone);
          });
        }
        "selectedSTT" => {
          if valueChanged {
            self.logger.debug(&format!(
              "Service: Updating voice service with new STT setting from '{}' to '{}'",
              currentSettings.selectedSTT, settings.selectedSTT
            ));
          }

          let mut voiceServiceLock = self.voiceService.try_lock().unwrap();
          voiceServiceLock.setFromSettings(settings);
        }
        "localTtsAddress" => {
          let ttsServiceClone = self.ttsService.clone();
          let settingsClone = settings.clone();
          let loggerClone = self.logger.clone();
          let oldValue = currentSettings.localTtsAddress.clone();
          let newValue = settings.localTtsAddress.clone();
          async_runtime::spawn(async move {
            if valueChanged {
              loggerClone.debug(&format!(
                "Service: Local TTS address changed from '{}' to '{}'",
                oldValue, newValue
              ));
            }

            let mut ttsServiceLock = ttsServiceClone.lock().await;
            ttsServiceLock.setFromSettings(&settingsClone);
          });
        }
        "characterAiTtsUserToken" => {
          let ttsServiceClone = self.ttsService.clone();
          let settingsClone = settings.clone();
          let loggerClone = self.logger.clone();
          let hasOldValue = !currentSettings.characterAiTtsUserToken.is_empty();
          let hasNewValue = !settings.characterAiTtsUserToken.is_empty();
          async_runtime::spawn(async move {
            if valueChanged {
              let status = if !hasOldValue && hasNewValue {
                "added"
              } else if hasOldValue && !hasNewValue {
                "removed"
              } else {
                "updated"
              };
              loggerClone.debug(&format!(
                "Service: Character AI user token {} for TTS service",
                status
              ));
            }

            let mut ttsServiceLock = ttsServiceClone.lock().await;
            ttsServiceLock.setFromSettings(&settingsClone);
          });
        }
        "characterAiTtsCharacterId" => {
          let ttsServiceClone = self.ttsService.clone();
          let settingsClone = settings.clone();
          let loggerClone = self.logger.clone();
          let oldValue = currentSettings.characterAiTtsCharacterId.clone();
          let newValue = settings.characterAiTtsCharacterId.clone();
          async_runtime::spawn(async move {
            if valueChanged {
              loggerClone.debug(&format!(
                "Service: Character AI character ID changed from '{}' to '{}'",
                oldValue, newValue
              ));
            }

            let mut ttsServiceLock = ttsServiceClone.lock().await;
            ttsServiceLock.setFromSettings(&settingsClone);
          });
        }
        "localSttModels" => {
          if valueChanged {
            self.logger.debug(&format!(
              "Service: Updating voice service with {} local STT models",
              settings.localSttModels.len()
            ));
          }

          let mut voiceServiceLock = self.voiceService.try_lock().unwrap();
          voiceServiceLock.setFromSettings(settings);
        }
        "wakeWord" => {
          if valueChanged {
            self.logger.debug(&format!(
              "Service: Updating voice service with new wake word from '{}' to '{}'",
              currentSettings.wakeWord, settings.wakeWord
            ));
          }

          let mut voiceServiceLock = self.voiceService.try_lock().unwrap();
          voiceServiceLock.setFromSettings(settings);
        }
        "listeningTimeoutSeconds" => {
          if valueChanged {
            self.logger.debug(&format!(
              "Service: Updating voice service with new listening timeout from {} to {}",
              currentSettings.listeningTimeoutSeconds, settings.listeningTimeoutSeconds
            ));
          }

          let mut voiceServiceLock = self.voiceService.try_lock().unwrap();
          voiceServiceLock.setFromSettings(settings);
        }
        "selectedVlm" => {
          let vlmServiceClone = self.vlmService.clone();
          let settingsClone = settings.clone();
          let loggerClone = self.logger.clone();
          let oldValue = currentSettings.selectedVlm.clone();
          let newValue = settings.selectedVlm.clone();
          async_runtime::spawn(async move {
            if valueChanged {
              loggerClone.debug(&format!(
                "Service: Updating VLM service with new VLM selection from '{}' to '{}'",
                oldValue, newValue
              ));
            }

            let mut vlmServiceLock = vlmServiceClone.lock().await;
            vlmServiceLock.setFromSettings(&settingsClone);
          });
        }
        "vlmLmStudioAddress" => {
          let vlmServiceClone = self.vlmService.clone();
          let settingsClone = settings.clone();
          let loggerClone = self.logger.clone();
          let oldValue = currentSettings.vlmLmStudioAddress.clone();
          let newValue = settings.vlmLmStudioAddress.clone();
          async_runtime::spawn(async move {
            if valueChanged {
              loggerClone.debug(&format!(
                "Service: VLM LM Studio address changed from '{}' to '{}'",
                oldValue, newValue
              ));
            }

            let mut vlmServiceLock = vlmServiceClone.lock().await;
            vlmServiceLock.setFromSettings(&settingsClone);
          });
        }
        "showCharacterWindow" => {
          let loggerClone = self.logger.clone();
          let appHandle = self.appHandle.clone();
          let shouldShow = settings.showCharacterWindow;

          if valueChanged {
            if settings.showCharacterWindow {
              self
                .logger
                .info("Service: Character window enabled by user setting");
            } else {
              self
                .logger
                .info("Service: Character window disabled by user setting");
            }
          }

          async_runtime::spawn(async move {
            loggerClone.info(&format!(
              "Service: Character window state should be: {}",
              shouldShow
            ));

            if let Some(state) = appHandle.try_state::<crate::AppState>() {
              if shouldShow {
                loggerClone.info("Service: Attempting to show character window as per setting");
                let controller = state.characterWindowController.lock().await;
                let result = controller.createCharacterWindow().await;
                if result.status == Status::Success {
                  let showResult = controller.showCharacterWindow().await;
                  if showResult.status == Status::Success {
                    loggerClone
                      .success("Service: Character window shown successfully based on setting");
                  } else {
                    loggerClone.error(&format!(
                      "Service: Failed to show character window: {}",
                      showResult.message
                    ));
                  }
                } else {
                  loggerClone.error(&format!(
                    "Service: Failed to create character window: {}",
                    result.message
                  ));
                }
              } else {
                loggerClone.info("Service: Attempting to hide character window as per setting");
                let controller = state.characterWindowController.lock().await;
                let result = controller.hideCharacterWindow().await;
                if result.status == Status::Success {
                  loggerClone
                    .success("Service: Character window hidden successfully based on setting");
                } else {
                  loggerClone.error(&format!(
                    "Service: Failed to hide character window: {}",
                    result.message
                  ));
                }
              }
            } else {
              loggerClone.error("Service: Could not access app state to control character window");
            }
          });
        }
        "debugWindowEnabled" => {
          let loggerClone = self.logger.clone();
          let appHandle = self.appHandle.clone();
          let shouldEnable = settings.debugWindowEnabled;

          if valueChanged {
            if settings.debugWindowEnabled {
              self
                .logger
                .info("Service: Debug window enabled by user setting");
            } else {
              self
                .logger
                .info("Service: Debug window disabled by user setting");
            }
          }

          async_runtime::spawn(async move {
            loggerClone.info(&format!(
              "Service: Debug window state should be: {}",
              shouldEnable
            ));

            if let Some(state) = appHandle.try_state::<crate::AppState>() {
              if shouldEnable {
                loggerClone.info("Service: Attempting to create debug window as per setting");
                let controller = state.debugWindowController.lock().await;
                let result = controller.createDebugWindow().await;
                if result.status == Status::Success {
                  loggerClone
                    .success("Service: Debug window created successfully based on setting");
                } else {
                  loggerClone.error(&format!(
                    "Service: Failed to create debug window: {}",
                    result.message
                  ));
                }
              } else {
                loggerClone.info("Service: Attempting to close debug window as per setting");
                let controller = state.debugWindowController.lock().await;
                let result = controller.closeDebugWindow().await;
                if result.status == Status::Success {
                  loggerClone.success("Service: Debug window closed successfully based on setting");
                } else {
                  loggerClone.error(&format!(
                    "Service: Failed to close debug window: {}",
                    result.message
                  ));
                }
              }
            } else {
              loggerClone.error("Service: Could not access app state to control debug window");
            }
          });
        }
        _ => {
          if valueChanged {
            self
              .logger
              .debug(&format!("Service: Updating unknown/other setting {}", key));
          }
        }
      }
    }
  }
}
