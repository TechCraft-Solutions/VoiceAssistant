/* sys lib */
use crate::AppState;
use tauri::State;

/* models */
use crate::models::{
  command::{Command, CommandTemplateExtended, PlatformInfo},
  response::{Response, Status},
};

/* services */
use crate::services::command::{get_all_command_templates, get_platform_info};

#[tauri::command]
pub async fn save_commands(
  state: State<'_, AppState>,
  commands: Vec<Command>,
) -> Result<Response<()>, String> {
  let logger = state.logger.clone();
  logger.debug(&format!("Route: Saving {} commands", commands.len()));

  let service = state.command_state.service.lock().await;

  let mut validation_errors = Vec::new();
  for command in &commands {
    if let Err(errors) = service.validate_command(command).await {
      logger.error(&format!(
        "Route: Command validation failed for '{}': {}",
        command.name,
        errors.join(", ")
      ));
      validation_errors.extend(errors);
    }
  }

  if !validation_errors.is_empty() {
    logger.error(&format!(
      "Route: Command validation failed: {}",
      validation_errors.join(", ")
    ));
    return Ok(Response::new(
      Status::Error,
      format!("Validation failed: {}", validation_errors.join(", ")),
      (),
    ));
  }

  logger.debug("Route: Commands validated successfully");

  if let Err(e) = service.save_all_commands(commands.clone()).await {
    logger.error(&format!("Route: Failed to save commands: {}", e));
    return Ok(Response::new(
      Status::Error,
      format!("Failed to save commands: {}", e),
      (),
    ));
  }

  let message = format!("Successfully saved {} commands", commands.len());
  logger.success(&message);

  Ok(Response::new(Status::Success, message, ()))
}

#[tauri::command]
pub async fn load_commands(state: State<'_, AppState>) -> Result<Response<Vec<Command>>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Loading commands");

  let service = state.command_state.service.lock().await;
  let commands = service.get_commands();

  logger.success(&format!("Route: Loaded {} commands", commands.len()));

  Ok(Response::new(
    Status::Success,
    format!("Loaded {} commands", commands.len()),
    commands,
  ))
}

#[tauri::command]
pub async fn get_current_platform() -> Result<PlatformInfo, String> {
  Ok(get_platform_info())
}

#[tauri::command]
pub async fn get_command_templates() -> Result<Vec<CommandTemplateExtended>, String> {
  Ok(get_all_command_templates())
}
