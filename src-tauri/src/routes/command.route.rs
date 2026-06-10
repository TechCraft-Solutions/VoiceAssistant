/* sys lib */
use crate::AppState;
use tauri::{AppHandle, State};

/* models */
use crate::models::{
  command::{Command, CommandTemplateExtended, PlatformInfo},
  response::{Response, Status},
};

/* services */
use crate::services::command::{get_all_command_templates, get_platform_info};

#[tauri::command]
pub async fn save_commands(
  app: AppHandle,
  state: State<'_, AppState>,
  commands: Vec<Command>,
) -> Result<Response<()>, String> {
  let logger = state.logger.clone();
  logger.debug(&format!("Route: Saving {} commands", commands.len()));

  let controller = state.command_state.controller.lock().await;
  let commandsLen = commands.len();
  let result = controller.save_commands(app, commands).await;

  if result.status == Status::Success {
    logger.success(&format!(
      "Route: {} commands saved - {}",
      commandsLen, result.message
    ));
  } else {
    logger.error(&format!(
      "Route: Failed to save commands - {}",
      result.message
    ));
  }

  Ok(result)
}

#[tauri::command]
pub async fn load_commands(
  app: AppHandle,
  state: State<'_, AppState>,
) -> Result<Response<Vec<Command>>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Loading commands");

  let controller = state.command_state.controller.lock().await;
  let result = controller.load_commands(app).await;

  if result.status == Status::Success {
    logger.success(&format!(
      "Route: {} commands loaded - {}",
      result.data.len(),
      result.message
    ));
  } else {
    logger.error(&format!(
      "Route: Failed to load commands - {}",
      result.message
    ));
  }

  Ok(result)
}

#[tauri::command]
pub async fn get_current_platform() -> Result<PlatformInfo, String> {
  Ok(get_platform_info())
}

#[tauri::command]
pub async fn get_command_templates() -> Result<Vec<CommandTemplateExtended>, String> {
  Ok(get_all_command_templates())
}
