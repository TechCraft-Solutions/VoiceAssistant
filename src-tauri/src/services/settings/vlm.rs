use std::sync::Arc;
use tauri::async_runtime;
use tokio::sync::Mutex as TokioMutex;

use crate::services::vlm::VlmService;

use crate::services::settings_handler::{SettingHandler, SettingsHandlerRegistry};

pub fn register_vlm_handlers(
  mut registry: SettingsHandlerRegistry,
  vlm_service: Arc<TokioMutex<VlmService>>,
) -> SettingsHandlerRegistry {
  {
    let vlm_svc = vlm_service.clone();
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
    let vlm_svc = vlm_service.clone();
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

  registry
}
