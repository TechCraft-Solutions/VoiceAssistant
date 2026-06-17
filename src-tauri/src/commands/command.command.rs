use crate::AppState;
use tauri::State;

use crate::models::{
  command::{Command, CommandTemplateExtended, PlatformInfo},
  response::{Response, Status},
};

use crate::services::command::{get_all_command_templates, get_platform_info};

#[tauri::command]
pub async fn save_commands(
  state: State<'_, AppState>,
  commands: Vec<Command>,
) -> Result<Response<()>, String> {
  let service = state.command_state.service.lock().await;
  service.save_all_commands(commands.clone()).await?;

  let message = format!("Successfully saved {} commands", commands.len());
  Ok(Response::new(Status::Success, message, ()))
}

#[tauri::command]
pub async fn load_commands(state: State<'_, AppState>) -> Result<Response<Vec<Command>>, String> {
  let service = state.command_state.service.lock().await;
  let commands = service.get_commands();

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
