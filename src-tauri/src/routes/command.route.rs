/* sys lib */
use crate::AppState;
use tauri::{AppHandle, State};

/* models */
use crate::models::{command::Command, response::Response};

#[tauri::command]
#[allow(non_snake_case)]
pub async fn saveCommands(
  app: AppHandle,
  state: State<'_, AppState>,
  commands: Vec<Command>,
) -> Result<Response<()>, String> {
  let controller = state.commandController.lock().await;
  Ok(controller.saveCommands(app, commands).await)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn loadCommands(
  app: AppHandle,
  state: State<'_, AppState>,
) -> Result<Response<Vec<Command>>, String> {
  let controller = state.commandController.lock().await;
  Ok(controller.loadCommands(app).await)
}
