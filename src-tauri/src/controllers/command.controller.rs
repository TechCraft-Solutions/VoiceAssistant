/* sys lib */
use std::sync::{Arc, Mutex};
use tauri::AppHandle;

/* models */
use crate::models::response::Response;

/* services */
use crate::services::command::CommandService;

#[allow(non_snake_case)]
pub struct CommandController {
  pub commandService: Arc<Mutex<CommandService>>,
}

impl CommandController {
  #[allow(non_snake_case)]
  pub fn new(commandService: Arc<Mutex<CommandService>>) -> Self {
    Self { commandService }
  }

  #[allow(non_snake_case)]
  pub fn saveCommands(&self, app: AppHandle, commands: String) -> Response {
    let executor = self.commandService.lock().unwrap();
    executor.saveCommands(app, commands)
  }

  #[allow(non_snake_case)]
  pub fn loadCommands(&self, app: AppHandle) -> Response {
    let executor = self.commandService.lock().unwrap();
    executor.loadCommands(app)
  }
}
