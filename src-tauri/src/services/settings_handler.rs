use std::collections::HashMap;
use std::sync::Arc;
use tauri::async_runtime;
use tauri::Manager;
use tokio::sync::Mutex as TokioMutex;

use crate::helpers::debug_logger::Logger;
use crate::models::response::Status;
use crate::models::settings::SettingsModel;
use crate::services::{ai::AiService, tts::TtsService, vlm::VlmService, voice::VoiceService};
use crate::AppState;

#[derive(Clone)]
pub struct HandlerServices {
  pub voice_service: Arc<TokioMutex<VoiceService>>,
  pub tts_service: Arc<TokioMutex<TtsService>>,
  pub ai_service: Arc<TokioMutex<AiService>>,
  pub vlm_service: Arc<TokioMutex<VlmService>>,
  pub app_handle: tauri::AppHandle,
}

pub struct SettingHandler {
  key: &'static str,
  handler: Box<dyn Fn(&str, &SettingsModel, &SettingsModel, Logger) + Send + 'static>,
}

impl SettingHandler {
  pub fn new(key: &'static str) -> Self {
    Self {
      key,
      handler: Box::new(|_, _, _, _| {}),
    }
  }

  pub fn on_change<F>(mut self, handler: F) -> Self
  where
    F: Fn(&str, &SettingsModel, &SettingsModel, Logger) + Send + 'static,
  {
    self.handler = Box::new(handler);
    self
  }

  pub fn execute(
    &self,
    key: &str,
    new_settings: &SettingsModel,
    old_settings: &SettingsModel,
    logger: Logger,
  ) {
    (self.handler)(key, new_settings, old_settings, logger);
  }
}

pub struct SettingsHandlerRegistry {
  handlers: HashMap<&'static str, SettingHandler>,
}

impl SettingsHandlerRegistry {
  pub fn new() -> Self {
    Self {
      handlers: HashMap::new(),
    }
  }

  pub fn register(&mut self, handler: SettingHandler) -> &mut Self {
    self.handlers.insert(handler.key, handler);
    self
  }

  pub fn handle(
    &self,
    key: &str,
    new_settings: &SettingsModel,
    old_settings: &SettingsModel,
    logger: Logger,
  ) {
    if let Some(handler) = self.handlers.get(key) {
      handler.execute(key, new_settings, old_settings, logger);
    }
  }
}

pub fn build_settings_registry(
  services: HandlerServices,
  logger: Logger,
) -> SettingsHandlerRegistry {
  let mut registry = SettingsHandlerRegistry::new();

  registry.register(SettingHandler::new("currentTheme").on_change(
    |_key, settings, currentSettings, l| {
      let l_clone = l.clone();
      let theme = settings.currentTheme.clone();
      let old_theme = currentSettings.currentTheme.clone();
      async_runtime::spawn(async move {
        l_clone.info(&format!(
          "Service: Theme changed from '{}' to '{}'",
          old_theme, theme
        ));
      });
    },
  ));

  {
    let vs = services.voice_service.clone();
    registry.register(SettingHandler::new("selectedVoiceLanguage").on_change(
      move |_key, settings, currentSettings, l| {
        l.debug(&format!(
          "Service: Updating voice service with new language setting from '{}' to '{}'",
          currentSettings.selectedVoiceLanguage, settings.selectedVoiceLanguage
        ));
        let vs_clone = vs.clone();
        let s = settings.clone();
        async_runtime::spawn(async move {
          let mut voice_service_lock = vs_clone.lock().await;
          voice_service_lock.setFromSettings(&s);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("selectedAI").on_change(
      move |_key, settings, currentSettings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let old_value = currentSettings.selectedAI.clone();
        let new_value = settings.selectedAI.clone();
        async_runtime::spawn(async move {
          logger_clone.debug(&format!(
            "Service: Updating AI service with new AI selection from '{}' to '{}'",
            old_value, new_value
          ));
          let mut ai_service_lock = ai_service_clone.lock().await;
          ai_service_lock.setFromSettings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("openAiApiKey").on_change(
      move |_key, settings, currentSettings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !currentSettings.openAiApiKey.is_empty();
        let has_new_value = !settings.openAiApiKey.is_empty();
        async_runtime::spawn(async move {
          let status = if !has_old_value && has_new_value {
            "added"
          } else if has_old_value && !has_new_value {
            "removed"
          } else {
            "updated"
          };
          logger_clone.debug(&format!(
            "Service: OpenAI API key {} for AI service",
            status
          ));
          let mut ai_service_lock = ai_service_clone.lock().await;
          ai_service_lock.setFromSettings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("anthropicApiKey").on_change(
      move |_key, settings, currentSettings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !currentSettings.anthropicApiKey.is_empty();
        let has_new_value = !settings.anthropicApiKey.is_empty();
        async_runtime::spawn(async move {
          let status = if !has_old_value && has_new_value {
            "added"
          } else if has_old_value && !has_new_value {
            "removed"
          } else {
            "updated"
          };
          logger_clone.debug(&format!(
            "Service: Anthropic API key {} for AI service",
            status
          ));
          let mut ai_service_lock = ai_service_clone.lock().await;
          ai_service_lock.setFromSettings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    let tts_svc = services.tts_service.clone();
    let vlm_svc = services.vlm_service.clone();
    registry.register(SettingHandler::new("googleGeminiApiKey").on_change(
      move |_key, settings, currentSettings, l| {
        let ai_service_clone = ai_svc.clone();
        let tts_service_clone = tts_svc.clone();
        let vlm_service_clone = vlm_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !currentSettings.googleGeminiApiKey.is_empty();
        let has_new_value = !settings.googleGeminiApiKey.is_empty();
        async_runtime::spawn(async move {
          let status = if !has_old_value && has_new_value {
            "added"
          } else if has_old_value && !has_new_value {
            "removed"
          } else {
            "updated"
          };
          logger_clone.debug(&format!(
            "Service: Google Gemini API key {} for AI, TTS, and VLM services",
            status
          ));
          let mut ai_service_lock = ai_service_clone.lock().await;
          ai_service_lock.setFromSettings(&settings_clone);
          let mut tts_service_lock = tts_service_clone.lock().await;
          tts_service_lock.setFromSettings(&settings_clone);
          let mut vlm_service_lock = vlm_service_clone.lock().await;
          vlm_service_lock.setFromSettings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("grokApiKey").on_change(
      move |_key, settings, currentSettings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !currentSettings.grokApiKey.is_empty();
        let has_new_value = !settings.grokApiKey.is_empty();
        async_runtime::spawn(async move {
          let status = if !has_old_value && has_new_value {
            "added"
          } else if has_old_value && !has_new_value {
            "removed"
          } else {
            "updated"
          };
          logger_clone.debug(&format!("Service: Grok API key {} for AI service", status));
          let mut ai_service_lock = ai_service_clone.lock().await;
          ai_service_lock.setFromSettings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("deepseekApiKey").on_change(
      move |_key, settings, currentSettings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !currentSettings.deepseekApiKey.is_empty();
        let has_new_value = !settings.deepseekApiKey.is_empty();
        async_runtime::spawn(async move {
          let status = if !has_old_value && has_new_value {
            "added"
          } else if has_old_value && !has_new_value {
            "removed"
          } else {
            "updated"
          };
          logger_clone.debug(&format!(
            "Service: Deepseek API key {} for AI service",
            status
          ));
          let mut ai_service_lock = ai_service_clone.lock().await;
          ai_service_lock.setFromSettings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("qwenApiKey").on_change(
      move |_key, settings, currentSettings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !currentSettings.qwenApiKey.is_empty();
        let has_new_value = !settings.qwenApiKey.is_empty();
        async_runtime::spawn(async move {
          let status = if !has_old_value && has_new_value {
            "added"
          } else if has_old_value && !has_new_value {
            "removed"
          } else {
            "updated"
          };
          logger_clone.debug(&format!("Service: Qwen API key {} for AI service", status));
          let mut ai_service_lock = ai_service_clone.lock().await;
          ai_service_lock.setFromSettings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("lmStudioAddress").on_change(
      move |_key, settings, currentSettings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let old_value = currentSettings.lmStudioAddress.clone();
        let new_value = settings.lmStudioAddress.clone();
        async_runtime::spawn(async move {
          logger_clone.debug(&format!(
            "Service: LM Studio address changed from '{}' to '{}'",
            old_value, new_value
          ));
          let mut ai_service_lock = ai_service_clone.lock().await;
          ai_service_lock.setFromSettings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("ollamaAddress").on_change(
      move |_key, settings, currentSettings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let old_value = currentSettings.ollamaAddress.clone();
        let new_value = settings.ollamaAddress.clone();
        async_runtime::spawn(async move {
          logger_clone.debug(&format!(
            "Service: Ollama address changed from '{}' to '{}'",
            old_value, new_value
          ));
          let mut ai_service_lock = ai_service_clone.lock().await;
          ai_service_lock.setFromSettings(&settings_clone);
        });
      },
    ));
  }

  {
    let tts_svc = services.tts_service.clone();
    registry.register(SettingHandler::new("selectedTTS").on_change(
      move |_key, settings, currentSettings, l| {
        let tts_service_clone = tts_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let old_value = currentSettings.selectedTTS.clone();
        let new_value = settings.selectedTTS.clone();
        async_runtime::spawn(async move {
          logger_clone.debug(&format!(
            "Service: Updating TTS service with new TTS selection from '{}' to '{}'",
            old_value, new_value
          ));
          let mut tts_service_lock = tts_service_clone.lock().await;
          tts_service_lock.setFromSettings(&settings_clone);
        });
      },
    ));
  }

  {
    let vs = services.voice_service.clone();
    registry.register(SettingHandler::new("selectedSTT").on_change(
      move |_key, settings, currentSettings, l| {
        l.debug(&format!(
          "Service: Updating voice service with new STT setting from '{}' to '{}'",
          currentSettings.selectedSTT, settings.selectedSTT
        ));
        let vs_clone = vs.clone();
        let s = settings.clone();
        async_runtime::spawn(async move {
          let mut voice_service_lock = vs_clone.lock().await;
          voice_service_lock.setFromSettings(&s);
        });
      },
    ));
  }

  {
    let tts_svc = services.tts_service.clone();
    registry.register(SettingHandler::new("localTtsAddress").on_change(
      move |_key, settings, currentSettings, l| {
        let tts_service_clone = tts_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let old_value = currentSettings.localTtsAddress.clone();
        let new_value = settings.localTtsAddress.clone();
        async_runtime::spawn(async move {
          logger_clone.debug(&format!(
            "Service: Local TTS address changed from '{}' to '{}'",
            old_value, new_value
          ));
          let mut tts_service_lock = tts_service_clone.lock().await;
          tts_service_lock.setFromSettings(&settings_clone);
        });
      },
    ));
  }

  {
    let vs = services.voice_service.clone();
    registry.register(SettingHandler::new("localSttModels").on_change(
      move |_key, settings, _currentSettings, l| {
        l.debug(&format!(
          "Service: Updating voice service with {} local STT models",
          settings.localSttModels.len()
        ));
        let vs_clone = vs.clone();
        let s = settings.clone();
        async_runtime::spawn(async move {
          let mut voice_service_lock = vs_clone.lock().await;
          voice_service_lock.setFromSettings(&s);
        });
      },
    ));
  }

  {
    let vs = services.voice_service.clone();
    registry.register(SettingHandler::new("wakeWord").on_change(
      move |_key, settings, currentSettings, l| {
        l.debug(&format!(
          "Service: Updating voice service with new wake word from '{}' to '{}'",
          currentSettings.wakeWord, settings.wakeWord
        ));
        let vs_clone = vs.clone();
        let s = settings.clone();
        async_runtime::spawn(async move {
          let mut voice_service_lock = vs_clone.lock().await;
          voice_service_lock.setFromSettings(&s);
        });
      },
    ));
  }

  {
    let vs = services.voice_service.clone();
    registry.register(SettingHandler::new("listeningTimeoutSeconds").on_change(
      move |_key, settings, currentSettings, l| {
        l.debug(&format!(
          "Service: Updating voice service with new listening timeout from {} to {}",
          currentSettings.listeningTimeoutSeconds, settings.listeningTimeoutSeconds
        ));
        let vs_clone = vs.clone();
        let s = settings.clone();
        async_runtime::spawn(async move {
          let mut voice_service_lock = vs_clone.lock().await;
          voice_service_lock.setFromSettings(&s);
        });
      },
    ));
  }

  {
    let vlm_svc = services.vlm_service.clone();
    registry.register(SettingHandler::new("selectedVlm").on_change(
      move |_key, settings, currentSettings, l| {
        let vlm_service_clone = vlm_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let old_value = currentSettings.selectedVlm.clone();
        let new_value = settings.selectedVlm.clone();
        async_runtime::spawn(async move {
          logger_clone.debug(&format!(
            "Service: Updating VLM service with new VLM selection from '{}' to '{}'",
            old_value, new_value
          ));
          let mut vlm_service_lock = vlm_service_clone.lock().await;
          vlm_service_lock.setFromSettings(&settings_clone);
        });
      },
    ));
  }

  {
    let vlm_svc = services.vlm_service.clone();
    registry.register(SettingHandler::new("vlmLmStudioAddress").on_change(
      move |_key, settings, currentSettings, l| {
        let vlm_service_clone = vlm_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let old_value = currentSettings.vlmLmStudioAddress.clone();
        let new_value = settings.vlmLmStudioAddress.clone();
        async_runtime::spawn(async move {
          logger_clone.debug(&format!(
            "Service: VLM LM Studio address changed from '{}' to '{}'",
            old_value, new_value
          ));
          let mut vlm_service_lock = vlm_service_clone.lock().await;
          vlm_service_lock.setFromSettings(&settings_clone);
        });
      },
    ));
  }

  {
    let app_handle = services.app_handle.clone();
    registry.register(SettingHandler::new("characterWindowEnabled").on_change(
      move |_key, settings, _currentSettings, l| {
        let logger_clone = l.clone();
        let app_handle_clone = app_handle.clone();
        let should_enable = settings.characterWindowEnabled;

        if settings.characterWindowEnabled {
          l.info("Service: Character window enabled by user setting");
        } else {
          l.info("Service: Character window disabled by user setting");
        }

        async_runtime::spawn(async move {
          logger_clone.info(&format!(
            "Service: Character window state should be: {}",
            should_enable
          ));

          if let Some(state) = app_handle_clone.try_state::<AppState>() {
            if should_enable {
              logger_clone.info("Service: Attempting to show character window as per setting");
              let service = state.characterWindowService.lock().await;
              let result = service.createCharacterWindow().await;
              if result.status == Status::Success {
                logger_clone
                  .success("Service: Character window created successfully based on setting");
              } else {
                logger_clone.error(&format!(
                  "Service: Failed to create character window: {}",
                  result.message
                ));
              }
            } else {
              logger_clone.info("Service: Attempting to hide character window as per setting");
              let service = state.characterWindowService.lock().await;
              let result = service.closeCharacterWindow().await;
              if result.status == Status::Success {
                logger_clone
                  .success("Service: Character window closed successfully based on setting");
              } else {
                logger_clone.error(&format!(
                  "Service: Failed to hide character window: {}",
                  result.message
                ));
              }
            }
          } else {
            logger_clone.error("Service: Could not access app state to control character window");
          }
        });
      },
    ));
  }

  {
    let app_handle = services.app_handle.clone();
    registry.register(SettingHandler::new("debugWindowEnabled").on_change(
      move |_key, settings, _currentSettings, l| {
        let logger_clone = l.clone();
        let app_handle_clone = app_handle.clone();
        let should_enable = settings.debugWindowEnabled;

        if settings.debugWindowEnabled {
          l.info("Service: Debug window enabled by user setting");
        } else {
          l.info("Service: Debug window disabled by user setting");
        }

        async_runtime::spawn(async move {
          logger_clone.info(&format!(
            "Service: Debug window state should be: {}",
            should_enable
          ));

          if let Some(state) = app_handle_clone.try_state::<AppState>() {
            if should_enable {
              logger_clone.info("Service: Attempting to create debug window as per setting");
              let service = state.debugWindowService.lock().await;
              let result = service.createDebugWindow().await;
              if result.status == Status::Success {
                logger_clone.success("Service: Debug window created successfully based on setting");
              } else {
                logger_clone.error(&format!(
                  "Service: Failed to create debug window: {}",
                  result.message
                ));
              }
            } else {
              logger_clone.info("Service: Attempting to close debug window as per setting");
              let service = state.debugWindowService.lock().await;
              let result = service.closeDebugWindow().await;
              if result.status == Status::Success {
                logger_clone.success("Service: Debug window closed successfully based on setting");
              } else {
                logger_clone.error(&format!(
                  "Service: Failed to close debug window: {}",
                  result.message
                ));
              }
            }
          } else {
            logger_clone.error("Service: Could not access app state to control debug window");
          }
        });
      },
    ));
  }

  registry
}
