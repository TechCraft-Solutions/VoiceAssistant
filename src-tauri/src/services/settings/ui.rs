use tauri::async_runtime;
use tauri::Manager;

use crate::models::response::Status;
use crate::services::settings_handler::{SettingHandler, SettingsHandlerRegistry};
use crate::utils::debug_logger::Logger;
use crate::AppState;

fn status_to_string(status: Status) -> &'static str {
  match status {
    Status::Success => "Success",
    Status::Info => "Info",
    Status::Warning => "Warning",
    Status::Error => "Error",
    _ => "Unknown",
  }
}

async fn handle_character_window_change(
  app_handle: tauri::AppHandle,
  should_enable: bool,
  logger: Logger,
) {
  logger.info("[CHAR_HANDLER] Attempting to get AppState...");
  if let Some(state) = app_handle.try_state::<AppState>() {
    logger.info("[CHAR_HANDLER] AppState acquired successfully");
    if should_enable {
      handle_character_window_enable(&state, &logger).await;
    } else {
      handle_character_window_disable(&state, &logger).await;
    }
  } else {
    logger.error("[CHAR_HANDLER] Could not access app state to control character window");
  }
  logger.info("[CHAR_HANDLER] Async task completing");
}

async fn handle_character_window_enable(state: &AppState, logger: &Logger) {
  logger.info("Service: Attempting to show character window as per setting");
  logger.info("[CHAR_HANDLER] Locking character_window_service...");
  let service = state.character_window_service.lock().await;
  logger
    .info("[CHAR_HANDLER] character_window_service locked. Calling create_character_window()...");
  let result = service.create_character_window().await;
  let status_str = status_to_string(result.status.clone());
  logger.info(&format!(
    "[CHAR_HANDLER] create_character_window returned. status={}, message={}",
    status_str, result.message
  ));
  if result.status == Status::Success {
    logger.success("Service: Character window created successfully based on setting");
  } else {
    logger.error(&format!(
      "Service: Failed to create character window: {}",
      result.message
    ));
  }
}

async fn handle_character_window_disable(state: &AppState, logger: &Logger) {
  logger.info("Service: Attempting to hide character window as per setting");
  logger.info("[CHAR_HANDLER] Locking character_window_service for close...");
  let service = state.character_window_service.lock().await;
  let result = service.close_character_window().await;
  if result.status == Status::Success {
    logger.success("Service: Character window closed successfully based on setting");
  } else {
    logger.error(&format!(
      "Service: Failed to hide character window: {}",
      result.message
    ));
  }
}

pub fn register_ui_handlers(
  mut registry: SettingsHandlerRegistry,
  app_handle: tauri::AppHandle,
) -> SettingsHandlerRegistry {
  {
    let app_handle_clone = app_handle.clone();
    registry.register(SettingHandler::new("character_window_enabled").on_change(
      move |_key, settings, _current_settings, l| {
        let logger_clone = l.clone();
        let app_handle_clone = app_handle_clone.clone();
        let should_enable = settings.character_window_enabled;

        l.info(&format!(
          "[CHAR_HANDLER] character_window_enabled changed handler triggered. value={}",
          should_enable
        ));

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
          handle_character_window_change(app_handle_clone, should_enable, logger_clone).await;
        });
        l.info("[CHAR_HANDLER] async_runtime::spawn called, handler returning");
      },
    ));
  }

  {
    let app_handle_clone = app_handle.clone();
    registry.register(SettingHandler::new("debug_window_enabled").on_change(
      move |_key, settings, _current_settings, l| {
        let logger_clone = l.clone();
        let app_handle_clone = app_handle_clone.clone();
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
                _ => "Unknown",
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
