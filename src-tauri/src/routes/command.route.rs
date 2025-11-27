/* sys lib */
use crate::AppState;
use tauri::{AppHandle, State};

/* models */
use crate::models::{
  command::Command,
  response::{Response, Status},
};

#[tauri::command]
#[allow(non_snake_case)]
pub async fn saveCommands(
  app: AppHandle,
  state: State<'_, AppState>,
  commands: Vec<Command>,
) -> Result<Response<()>, String> {
  let logger = state.logger.clone();
  logger.debug(&format!("Route: Saving {} commands", commands.len()));

  let controller = state.commandController.lock().await;
  let commandsLen = commands.len();
  let result = controller.saveCommands(app, commands).await;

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
#[allow(non_snake_case)]
pub async fn loadCommands(
  app: AppHandle,
  state: State<'_, AppState>,
) -> Result<Response<Vec<Command>>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Loading commands");

  let controller = state.commandController.lock().await;
  let result = controller.loadCommands(app).await;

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
