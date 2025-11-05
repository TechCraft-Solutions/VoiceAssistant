/* sys lib */
use std::sync::Arc;
use tauri::AppHandle;
use tokio::sync::Mutex;

/* models */
use crate::models::{
  command::Command,
  response::{Response, Status},
};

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
  pub async fn saveCommands(&self, _app: AppHandle, commands: Vec<Command>) -> Response<()> {
    let executor = self.commandService.lock().await;

    let mut validationErrors = Vec::new();
    for command in &commands {
      if let Err(errors) = executor.validateCommand(command).await {
        validationErrors.extend(errors);
      }
    }

    if !validationErrors.is_empty() {
      return Response::new(
        Status::Error,
        format!("Validation failed: {}", validationErrors.join(", ")),
        (),
      );
    }

    Response::new(
      Status::Success,
      "Commands validated successfully (saving needs implementation)".to_string(),
      (),
    )
  }

  #[allow(non_snake_case)]
  pub async fn loadCommands(&self, _app: AppHandle) -> Response<Vec<Command>> {
    let executor = self.commandService.lock().await;
    let commands = executor.getCommands();

    Response::new(
      Status::Success,
      format!("Loaded {} commands", commands.len()),
      commands,
    )
  }
}
