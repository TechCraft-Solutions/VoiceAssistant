use std::sync::Arc;
use tauri::async_runtime;
use tokio::sync::Mutex as TokioMutex;

use crate::services::voice::VoiceService;

use crate::services::settings_handler::{SettingHandler, SettingsHandlerRegistry};

pub fn register_voice_handlers(
  mut registry: SettingsHandlerRegistry,
  voice_service: Arc<TokioMutex<VoiceService>>,
) -> SettingsHandlerRegistry {
  {
    let vs = voice_service.clone();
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
    let vs = voice_service.clone();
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
    let vs = voice_service.clone();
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
    let vs = voice_service.clone();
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
    let vs = voice_service.clone();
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

  registry
}
