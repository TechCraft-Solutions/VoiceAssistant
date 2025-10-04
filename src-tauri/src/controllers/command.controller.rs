/* sys lib */
use serde_json::{from_str, to_value, Value};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, State};

/* helpers */
use crate::helpers::file::FileHelper;

/* models */
use crate::models::{
  command::Command,
  response::{Response, Status},
};

/* services */
use crate::services::command_executor::CommandExecutor;

pub struct CommandController;

impl CommandController {
  #[allow(non_snake_case)]
  pub fn setCommands(
    commandExecutor: State<Arc<Mutex<CommandExecutor>>>,
    commands: Vec<Command>,
  ) -> Response {
    let executor = commandExecutor.lock().unwrap();
    executor.setCommands(commands);
    Response::new(
      Status::Success,
      "Commands updated successfully.".to_string(),
      Value::Null,
    )
  }

  #[allow(non_snake_case)]
  pub fn saveCommands(
    app: AppHandle,
    commands: String,
    commandExecutor: Arc<Mutex<CommandExecutor>>,
  ) -> Response {
    match FileHelper::saveCommandsToFile(&app, &commands) {
      Ok(_) => {
        let executor = commandExecutor.lock().unwrap();
        executor.reloadCommands();
        Response::new(
          Status::Success,
          "Commands saved and reloaded successfully.".to_string(),
          Value::Null,
        )
      }
      Err(e) => Response::new(
        Status::Error,
        format!("Failed to save commands: {}", e),
        Value::Null,
      ),
    }
  }

  #[allow(non_snake_case)]
  pub fn loadCommands(app: AppHandle, commandExecutor: Arc<Mutex<CommandExecutor>>) -> Response {
    match FileHelper::loadCommandsFromFile(&app) {
      Ok(commandsJson) => {
        let commands: Vec<Command> = from_str(&commandsJson).unwrap_or_else(|_| vec![]);
        let executor = commandExecutor.lock().unwrap();
        executor.setCommands(commands);
        Response::new(
          Status::Success,
          "Commands loaded successfully.".to_string(),
          to_value(commandsJson).unwrap(),
        )
      }
      Err(e) => Response::new(
        Status::Error,
        format!("Failed to load commands: {}", e),
        Value::Null,
      ),
    }
  }
}
