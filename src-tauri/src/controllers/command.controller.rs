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

/* helpers */
use crate::helpers::debug_logger::Logger;

#[allow(non_snake_case)]
pub struct CommandController {
  pub commandService: Arc<Mutex<CommandService>>,
  logger: Logger,
}

impl CommandController {
  #[allow(non_snake_case)]
  pub fn new(commandService: Arc<Mutex<CommandService>>, logger: Logger) -> Self {
    Self {
      commandService,
      logger,
    }
  }

  #[allow(non_snake_case)]
  pub async fn saveCommands(&self, _app: AppHandle, commands: Vec<Command>) -> Response<()> {
    self
      .logger
      .debug(&format!("Controller: Saving {} commands", commands.len()));

    let executor = self.commandService.lock().await;

    let mut validationErrors = Vec::new();
    for command in &commands {
      if let Err(errors) = executor.validateCommand(command).await {
        self.logger.error(&format!(
          "Controller: Command validation failed for '{}': {}",
          command.name,
          errors.join(", ")
        ));
        validationErrors.extend(errors);
      }
    }

    if !validationErrors.is_empty() {
      self.logger.error(&format!(
        "Controller: Command validation failed: {}",
        validationErrors.join(", ")
      ));

      return Response::new(
        Status::Error,
        format!("Validation failed: {}", validationErrors.join(", ")),
        (),
      );
    }

    self
      .logger
      .success("Controller: Commands validated successfully");

    if let Err(e) = executor.saveAllCommands(commands.clone()).await {
      self
        .logger
        .error(&format!("Controller: Failed to save commands: {}", e));
      return Response::new(Status::Error, format!("Failed to save commands: {}", e), ());
    }

    let message = format!("Successfully saved {} commands", commands.len());
    self.logger.success(&message);

    Response::new(Status::Success, message, ())
  }

  #[allow(non_snake_case)]
  pub async fn loadCommands(&self, _app: AppHandle) -> Response<Vec<Command>> {
    self.logger.debug("Controller: Loading commands");

    let executor = self.commandService.lock().await;
    let commands = executor.getCommands();

    self
      .logger
      .success(&format!("Controller: Loaded {} commands", commands.len()));

    Response::new(
      Status::Success,
      format!("Loaded {} commands", commands.len()),
      commands,
    )
  }
}
