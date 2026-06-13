use std::collections::HashMap;
use std::sync::Arc;
use tauri::async_runtime;
use tokio::sync::Mutex as TokioMutex;

use crate::helpers::debug_logger::Logger;
use crate::models::settings::SettingsModel;
use crate::services::{ai::AiService, tts::TtsService, vlm::VlmService, voice::VoiceService};
use crate::services::{character_window::CharacterWindowService, debug_window::DebugWindowService};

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

  registry =
    crate::services::settings::ai::register_ai_handlers(registry, services.ai_service.clone());
  registry = crate::services::settings::voice::register_voice_handlers(
    registry,
    services.voice_service.clone(),
  );
  registry =
    crate::services::settings::tts::register_tts_handlers(registry, services.tts_service.clone());
  registry =
    crate::services::settings::vlm::register_vlm_handlers(registry, services.vlm_service.clone());
  registry =
    crate::services::settings::ui::register_ui_handlers(registry, services.app_handle.clone());

  registry
}
