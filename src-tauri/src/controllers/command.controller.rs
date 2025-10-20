/* sys lib */
use std::sync::Arc;
use tauri::AppHandle;
use tokio::sync::Mutex;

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
  pub async fn saveCommands(&self, app: AppHandle, commands: String) -> Response {
    let executor = self.commandService.lock().await;
    executor.saveCommands(app, commands)
  }

  #[allow(non_snake_case)]
  pub async fn loadCommands(&self, app: AppHandle) -> Response {
    let executor = self.commandService.lock().await;
    executor.loadCommands(app)
  }
}
