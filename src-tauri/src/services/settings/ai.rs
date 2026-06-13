use std::sync::Arc;
use tauri::async_runtime;
use tokio::sync::Mutex as TokioMutex;

use crate::helpers::debug_logger::Logger;
use crate::models::settings::SettingsModel;
use crate::services::ai::AiService;

use crate::services::settings_handler::{SettingHandler, SettingsHandlerRegistry};

fn determine_api_key_status_change(has_old_value: bool, has_new_value: bool) -> &'static str {
  if !has_old_value && has_new_value {
    "added"
  } else if has_old_value && !has_new_value {
    "removed"
  } else {
    "updated"
  }
}

async fn update_ai_service_from_settings(
  ai_service: Arc<TokioMutex<AiService>>,
  settings: SettingsModel,
  logger: Logger,
  status: &'static str,
) {
  logger.debug(&format!("Service: AI API key {} for AI service", status));
  let mut ai_service_lock = ai_service.lock().await;
  ai_service_lock.set_from_settings(&settings);
}

pub fn register_ai_handlers(
  mut registry: SettingsHandlerRegistry,
  ai_service: Arc<TokioMutex<AiService>>,
) -> SettingsHandlerRegistry {
  {
    let ai_svc = ai_service.clone();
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
    let ai_svc = ai_service.clone();
    registry.register(SettingHandler::new("open_ai_api_key").on_change(
      move |_key, settings, current_settings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !current_settings.open_ai_api_key.is_empty();
        let has_new_value = !settings.open_ai_api_key.is_empty();
        let status = determine_api_key_status_change(has_old_value, has_new_value);
        async_runtime::spawn(async move {
          update_ai_service_from_settings(ai_service_clone, settings_clone, logger_clone, status)
            .await;
        });
      },
    ));
  }

  {
    let ai_svc = ai_service.clone();
    registry.register(SettingHandler::new("anthropic_api_key").on_change(
      move |_key, settings, current_settings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !current_settings.anthropic_api_key.is_empty();
        let has_new_value = !settings.anthropic_api_key.is_empty();
        let status = determine_api_key_status_change(has_old_value, has_new_value);
        async_runtime::spawn(async move {
          update_ai_service_from_settings(ai_service_clone, settings_clone, logger_clone, status)
            .await;
        });
      },
    ));
  }

  {
    let ai_svc = ai_service.clone();
    registry.register(SettingHandler::new("grok_api_key").on_change(
      move |_key, settings, current_settings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !current_settings.grok_api_key.is_empty();
        let has_new_value = !settings.grok_api_key.is_empty();
        let status = determine_api_key_status_change(has_old_value, has_new_value);
        async_runtime::spawn(async move {
          update_ai_service_from_settings(ai_service_clone, settings_clone, logger_clone, status)
            .await;
        });
      },
    ));
  }

  {
    let ai_svc = ai_service.clone();
    registry.register(SettingHandler::new("deepseek_api_key").on_change(
      move |_key, settings, current_settings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !current_settings.deepseek_api_key.is_empty();
        let has_new_value = !settings.deepseek_api_key.is_empty();
        let status = determine_api_key_status_change(has_old_value, has_new_value);
        async_runtime::spawn(async move {
          update_ai_service_from_settings(ai_service_clone, settings_clone, logger_clone, status)
            .await;
        });
      },
    ));
  }

  {
    let ai_svc = ai_service.clone();
    registry.register(SettingHandler::new("qwen_api_key").on_change(
      move |_key, settings, current_settings, l| {
        let ai_service_clone = ai_svc.clone();
        let settings_clone = settings.clone();
        let logger_clone = l.clone();
        let has_old_value = !current_settings.qwen_api_key.is_empty();
        let has_new_value = !settings.qwen_api_key.is_empty();
        let status = determine_api_key_status_change(has_old_value, has_new_value);
        async_runtime::spawn(async move {
          update_ai_service_from_settings(ai_service_clone, settings_clone, logger_clone, status)
            .await;
        });
      },
    ));
  }

  {
    let ai_svc = ai_service.clone();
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
    let ai_svc = ai_service.clone();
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

  registry
}
