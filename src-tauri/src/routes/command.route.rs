/* sys lib */
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, State};

/* controllers */
use crate::controllers::command::CommandController;

/* models */
use crate::models::{command::Command, response::Response};

/* services */
use crate::services::command_executor::CommandExecutor;

#[tauri::command]
#[allow(non_snake_case)]
pub fn setCommands(
  commandExecutor: State<Arc<Mutex<CommandExecutor>>>,
  commands: Vec<Command>,
) -> Response {
  CommandController::setCommands(commandExecutor, commands)
}

#[tauri::command]
#[allow(non_snake_case)]
pub fn saveCommands(
  app: AppHandle,
  commands: String,
  commandExecutor: State<Arc<Mutex<CommandExecutor>>>,
) -> Response {
  let executorArc = commandExecutor.inner().clone();
  CommandController::saveCommands(app, commands, executorArc)
}

#[tauri::command]
#[allow(non_snake_case)]
pub fn loadCommands(
  app: AppHandle,
  commandExecutor: State<Arc<Mutex<CommandExecutor>>>,
) -> Response {
  let executorArc = commandExecutor.inner().clone();
  CommandController::loadCommands(app, executorArc)
}
