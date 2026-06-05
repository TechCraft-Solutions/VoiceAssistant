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

pub struct CommandController {
  pub command_service: Arc<Mutex<CommandService>>,
  logger: Logger,
}

impl CommandController {
  pub fn new(command_service: Arc<Mutex<CommandService>>, logger: Logger) -> Self {
    Self {
      command_service,
      logger,
    }
  }

  pub async fn save_commands(&self, _app: AppHandle, commands: Vec<Command>) -> Response<()> {
    self
      .logger
      .debug(&format!("Controller: Saving {} commands", commands.len()));

    let executor = self.command_service.lock().await;

    let mut validation_errors = Vec::new();
    for command in &commands {
      if let Err(errors) = executor.validate_command(command).await {
        self.logger.error(&format!(
          "Controller: Command validation failed for '{}': {}",
          command.name,
          errors.join(", ")
        ));
        validation_errors.extend(errors);
      }
    }

    if !validation_errors.is_empty() {
      self.logger.error(&format!(
        "Controller: Command validation failed: {}",
        validation_errors.join(", ")
      ));

      return Response::new(
        Status::Error,
        format!("Validation failed: {}", validation_errors.join(", ")),
        (),
      );
    }

    self
      .logger
      .success("Controller: Commands validated successfully");

    if let Err(e) = executor.save_all_commands(commands.clone()).await {
      self
        .logger
        .error(&format!("Controller: Failed to save commands: {}", e));
      return Response::new(Status::Error, format!("Failed to save commands: {}", e), ());
    }

    let message = format!("Successfully saved {} commands", commands.len());
    self.logger.success(&message);

    Response::new(Status::Success, message, ())
  }

  pub async fn load_commands(&self, _app: AppHandle) -> Response<Vec<Command>> {
    self.logger.debug("Controller: Loading commands");

    let executor = self.command_service.lock().await;
    let commands = executor.get_commands();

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
