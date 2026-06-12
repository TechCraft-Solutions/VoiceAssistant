use std::collections::HashMap;
use std::sync::Arc;
use tauri::async_runtime;
use tauri::Manager;
use tokio::sync::Mutex as TokioMutex;

use crate::helpers::debug_logger::Logger;
use crate::models::response::Status;
use crate::models::settings::SettingsModel;
use crate::services::{ai::AiService, tts::TtsService, vlm::VlmService, voice::VoiceService};
use crate::services::{character_window::CharacterWindowService, debug_window::DebugWindowService};
use crate::AppState;

#[derive(Clone)]
pub struct HandlerServices {
  pub voice_service: Arc<TokioMutex<VoiceService>>,
  pub tts_service: Arc<TokioMutex<TtsService>>,
  pub ai_service: Arc<TokioMutex<AiService>>,
  pub vlm_service: Arc<TokioMutex<VlmService>>,
  pub character_window_service: Arc<TokioMutex<CharacterWindowService>>,
  pub debug_window_service: Arc<TokioMutex<DebugWindowService>>,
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

impl Default for SettingsHandlerRegistry {
  fn default() -> Self {
    Self::new()
  }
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
  _logger: Logger,
) -> SettingsHandlerRegistry {
  let mut registry = SettingsHandlerRegistry::new();

  registry.register(SettingHandler::new("current_theme").on_change(
    |_key, settings, current_settings, l| {
      let l_clone = l.clone();
      let theme = settings.current_theme.clone();
      let old_theme = current_settings.current_theme.clone();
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
    registry.register(SettingHandler::new("selected_voice_language").on_change(
      move |_key, settings, current_settings, l| {
        l.debug(&format!(
          "Service: Updating voice service with new language setting from '{}' to '{}'",
          current_settings.selected_voice_language, settings.selected_voice_language
        ));
        let vs_clone = vs.clone();
        let s = settings.clone();
        async_runtime::spawn(async move {
          let mut voice_service_lock = vs_clone.lock().await;
          voice_service_lock.set_from_settings(&s);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("selected_ai").on_change(
      move |_key, settings, current_settings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let old_value = current_settings.selected_ai.clone();
        let new_value = settings.selected_ai.clone();
        async_runtime::spawn(async move {
          logger_clone.debug(&format!(
            "Service: Updating AI service with new AI selection from '{}' to '{}'",
            old_value, new_value
          ));
          let mut ai_service_lock = ai_service_clone.lock().await;
          ai_service_lock.set_from_settings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("open_ai_api_key").on_change(
      move |_key, settings, current_settings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !current_settings.open_ai_api_key.is_empty();
        let has_new_value = !settings.open_ai_api_key.is_empty();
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
          ai_service_lock.set_from_settings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("anthropic_api_key").on_change(
      move |_key, settings, current_settings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !current_settings.anthropic_api_key.is_empty();
        let has_new_value = !settings.anthropic_api_key.is_empty();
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
          ai_service_lock.set_from_settings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    let tts_svc = services.tts_service.clone();
    let vlm_svc = services.vlm_service.clone();
    registry.register(SettingHandler::new("google_gemini_api_key").on_change(
      move |_key, settings, current_settings, l| {
        let ai_service_clone = ai_svc.clone();
        let tts_service_clone = tts_svc.clone();
        let vlm_service_clone = vlm_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !current_settings.google_gemini_api_key.is_empty();
        let has_new_value = !settings.google_gemini_api_key.is_empty();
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
          ai_service_lock.set_from_settings(&settings_clone);
          let mut tts_service_lock = tts_service_clone.lock().await;
          tts_service_lock.set_from_settings(&settings_clone);
          let mut vlm_service_lock = vlm_service_clone.lock().await;
          vlm_service_lock.set_from_settings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("grok_api_key").on_change(
      move |_key, settings, current_settings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !current_settings.grok_api_key.is_empty();
        let has_new_value = !settings.grok_api_key.is_empty();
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
          ai_service_lock.set_from_settings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("deepseek_api_key").on_change(
      move |_key, settings, current_settings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !current_settings.deepseek_api_key.is_empty();
        let has_new_value = !settings.deepseek_api_key.is_empty();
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
          ai_service_lock.set_from_settings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("qwen_api_key").on_change(
      move |_key, settings, current_settings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !current_settings.qwen_api_key.is_empty();
        let has_new_value = !settings.qwen_api_key.is_empty();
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
          ai_service_lock.set_from_settings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("lm_studio_address").on_change(
      move |_key, settings, current_settings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let old_value = current_settings.lm_studio_address.clone();
        let new_value = settings.lm_studio_address.clone();
        async_runtime::spawn(async move {
          logger_clone.debug(&format!(
            "Service: LM Studio address changed from '{}' to '{}'",
            old_value, new_value
          ));
          let mut ai_service_lock = ai_service_clone.lock().await;
          ai_service_lock.set_from_settings(&settings_clone);
        });
      },
    ));
  }

  {
    let ai_svc = services.ai_service.clone();
    registry.register(SettingHandler::new("ollama_address").on_change(
      move |_key, settings, current_settings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let old_value = current_settings.ollama_address.clone();
        let new_value = settings.ollama_address.clone();
        async_runtime::spawn(async move {
          logger_clone.debug(&format!(
            "Service: Ollama address changed from '{}' to '{}'",
            old_value, new_value
          ));
          let mut ai_service_lock = ai_service_clone.lock().await;
          ai_service_lock.set_from_settings(&settings_clone);
        });
      },
    ));
  }

  {
    let tts_svc = services.tts_service.clone();
    registry.register(SettingHandler::new("selected_tts").on_change(
      move |_key, settings, current_settings, l| {
        let tts_service_clone = tts_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let old_value = current_settings.selected_tts.clone();
        let new_value = settings.selected_tts.clone();
        async_runtime::spawn(async move {
          logger_clone.debug(&format!(
            "Service: Updating TTS service with new TTS selection from '{}' to '{}'",
            old_value, new_value
          ));
          let mut tts_service_lock = tts_service_clone.lock().await;
          tts_service_lock.set_from_settings(&settings_clone);
        });
      },
    ));
  }

  {
    let vs = services.voice_service.clone();
    registry.register(SettingHandler::new("selected_stt").on_change(
      move |_key, settings, current_settings, l| {
        l.debug(&format!(
          "Service: Updating voice service with new STT setting from '{}' to '{}'",
          current_settings.selected_stt, settings.selected_stt
        ));
        let vs_clone = vs.clone();
        let s = settings.clone();
        async_runtime::spawn(async move {
          let mut voice_service_lock = vs_clone.lock().await;
          voice_service_lock.set_from_settings(&s);
        });
      },
    ));
  }

  {
    let tts_svc = services.tts_service.clone();
    registry.register(SettingHandler::new("local_tts_address").on_change(
      move |_key, settings, current_settings, l| {
        let tts_service_clone = tts_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let old_value = current_settings.local_tts_address.clone();
        let new_value = settings.local_tts_address.clone();
        async_runtime::spawn(async move {
          logger_clone.debug(&format!(
            "Service: Local TTS address changed from '{}' to '{}'",
            old_value, new_value
          ));
          let mut tts_service_lock = tts_service_clone.lock().await;
          tts_service_lock.set_from_settings(&settings_clone);
        });
      },
    ));
  }

  {
    let vs = services.voice_service.clone();
    registry.register(SettingHandler::new("local_stt_models").on_change(
      move |_key, settings, _current_settings, l| {
        l.debug(&format!(
          "Service: Updating voice service with {} local STT models",
          settings.local_stt_models.len()
        ));
        let vs_clone = vs.clone();
        let s = settings.clone();
        async_runtime::spawn(async move {
          let mut voice_service_lock = vs_clone.lock().await;
          voice_service_lock.set_from_settings(&s);
        });
      },
    ));
  }

  {
    let vs = services.voice_service.clone();
    registry.register(SettingHandler::new("wake_word").on_change(
      move |_key, settings, current_settings, l| {
        l.debug(&format!(
          "Service: Updating voice service with new wake word from '{}' to '{}'",
          current_settings.wake_word, settings.wake_word
        ));
        let vs_clone = vs.clone();
        let s = settings.clone();
        async_runtime::spawn(async move {
          let mut voice_service_lock = vs_clone.lock().await;
          voice_service_lock.set_from_settings(&s);
        });
      },
    ));
  }

  {
    let vs = services.voice_service.clone();
    registry.register(SettingHandler::new("listening_timeout_seconds").on_change(
      move |_key, settings, current_settings, l| {
        l.debug(&format!(
          "Service: Updating voice service with new listening timeout from {} to {}",
          current_settings.listening_timeout_seconds, settings.listening_timeout_seconds
        ));
        let vs_clone = vs.clone();
        let s = settings.clone();
        async_runtime::spawn(async move {
          let mut voice_service_lock = vs_clone.lock().await;
          voice_service_lock.set_from_settings(&s);
        });
      },
    ));
  }

  {
    let vlm_svc = services.vlm_service.clone();
    registry.register(SettingHandler::new("selected_vlm").on_change(
      move |_key, settings, current_settings, l| {
        let vlm_service_clone = vlm_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let old_value = current_settings.selected_vlm.clone();
        let new_value = settings.selected_vlm.clone();
        async_runtime::spawn(async move {
          logger_clone.debug(&format!(
            "Service: Updating VLM service with new VLM selection from '{}' to '{}'",
            old_value, new_value
          ));
          let mut vlm_service_lock = vlm_service_clone.lock().await;
          vlm_service_lock.set_from_settings(&settings_clone);
        });
      },
    ));
  }

  {
    let vlm_svc = services.vlm_service.clone();
    registry.register(SettingHandler::new("vlm_lm_studio_address").on_change(
      move |_key, settings, current_settings, l| {
        let vlm_service_clone = vlm_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let old_value = current_settings.vlm_lm_studio_address.clone();
        let new_value = settings.vlm_lm_studio_address.clone();
        async_runtime::spawn(async move {
          logger_clone.debug(&format!(
            "Service: VLM LM Studio address changed from '{}' to '{}'",
            old_value, new_value
          ));
          let mut vlm_service_lock = vlm_service_clone.lock().await;
          vlm_service_lock.set_from_settings(&settings_clone);
        });
      },
    ));
  }

  {
    let app_handle = services.app_handle.clone();
    registry.register(SettingHandler::new("character_window_enabled").on_change(
      move |_key, settings, _current_settings, l| {
        let logger_clone = l.clone();
        let app_handle_clone = app_handle.clone();
        let should_enable = settings.character_window_enabled;

        l.info(&format!("[CHAR_HANDLER] character_window_enabled changed handler triggered. value={}", should_enable));

        if settings.character_window_enabled {
          l.info("Service: Character window enabled by user setting");
        } else {
          l.info("Service: Character window disabled by user setting");
        }

        l.info("[CHAR_HANDLER] About to spawn async task...");
        async_runtime::spawn(async move {
          logger_clone.info(&format!(
            "[CHAR_HANDLER] Async task started. character_window_enabled should be: {}",
            should_enable
          ));

          logger_clone.info("[CHAR_HANDLER] Attempting to get AppState...");
          if let Some(state) = app_handle_clone.try_state::<AppState>() {
            logger_clone.info("[CHAR_HANDLER] AppState acquired successfully");
            if should_enable {
              logger_clone.info("Service: Attempting to show character window as per setting");
              logger_clone.info("[CHAR_HANDLER] Locking character_window_service...");
              let service = state.character_window_service.lock().await;
              logger_clone.info("[CHAR_HANDLER] character_window_service locked. Calling create_character_window()...");
              let result = service.create_character_window().await;
              let status_str = match result.status {
                Status::Success => "Success",
                Status::Info => "Info",
                Status::Warning => "Warning",
                Status::Error => "Error",
              };
              logger_clone.info(&format!("[CHAR_HANDLER] create_character_window returned. status={}, message={}", status_str, result.message));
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
              logger_clone.info("[CHAR_HANDLER] Locking character_window_service for close...");
              let service = state.character_window_service.lock().await;
              let result = service.close_character_window().await;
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
            logger_clone.error("[CHAR_HANDLER] Could not access app state to control character window");
          }
          logger_clone.info("[CHAR_HANDLER] Async task completing");
        });
        l.info("[CHAR_HANDLER] async_runtime::spawn called, handler returning");
      },
    ));
  }

  {
    let app_handle = services.app_handle.clone();
    registry.register(SettingHandler::new("debug_window_enabled").on_change(
      move |_key, settings, _current_settings, l| {
        let logger_clone = l.clone();
        let app_handle_clone = app_handle.clone();
        let should_enable = settings.debug_window_enabled;

        l.info(&format!(
          "[DEBUG_HANDLER] debug_window_enabled changed handler triggered. value={}",
          should_enable
        ));

        if settings.debug_window_enabled {
          l.info("Service: Debug window enabled by user setting");
        } else {
          l.info("Service: Debug window disabled by user setting");
        }

        l.info("[DEBUG_HANDLER] About to spawn async task...");
        async_runtime::spawn(async move {
          logger_clone.info(&format!(
            "[DEBUG_HANDLER] Async task started. debug_window_enabled should be: {}",
            should_enable
          ));

          logger_clone.info("[DEBUG_HANDLER] Attempting to get AppState...");
          if let Some(state) = app_handle_clone.try_state::<AppState>() {
            logger_clone.info("[DEBUG_HANDLER] AppState acquired successfully");
            if should_enable {
              logger_clone.info("Service: Attempting to create debug window as per setting");
              logger_clone.info("[DEBUG_HANDLER] Locking debug_window_service...");
              let service = state.debug_window_service.lock().await;
              logger_clone.info(
                "[DEBUG_HANDLER] debug_window_service locked. Calling create_debug_window()...",
              );
              let result = service.create_debug_window().await;
              let status_str = match result.status {
                Status::Success => "Success",
                Status::Info => "Info",
                Status::Warning => "Warning",
                Status::Error => "Error",
              };
              logger_clone.info(&format!(
                "[DEBUG_HANDLER] create_debug_window returned. status={}, message={}",
                status_str, result.message
              ));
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
              logger_clone.info("[DEBUG_HANDLER] Locking debug_window_service for close...");
              let service = state.debug_window_service.lock().await;
              let result = service.close_debug_window().await;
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
            logger_clone
              .error("[DEBUG_HANDLER] Could not access app state to control debug window");
          }
          logger_clone.info("[DEBUG_HANDLER] Async task completing");
        });
        l.info("[DEBUG_HANDLER] async_runtime::spawn called, handler returning");
      },
    ));
  }

  registry
}
