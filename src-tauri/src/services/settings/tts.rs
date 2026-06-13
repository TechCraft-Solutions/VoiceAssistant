use std::sync::Arc;
use tauri::async_runtime;
use tokio::sync::Mutex as TokioMutex;

use crate::services::tts::TtsService;

use crate::services::settings_handler::{SettingHandler, SettingsHandlerRegistry};

pub fn register_tts_handlers(
  mut registry: SettingsHandlerRegistry,
  tts_service: Arc<TokioMutex<TtsService>>,
) -> SettingsHandlerRegistry {
  {
    let tts_svc = tts_service.clone();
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
    let tts_svc = tts_service.clone();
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

  registry
}
