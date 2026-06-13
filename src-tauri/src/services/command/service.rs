use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tauri::{AppHandle, Emitter};

use crate::errors::MutexResult;
use crate::helpers::debug_logger::Logger;
use crate::models::command::Command;
use crate::services::base_crud_service::BaseCrudService;

use super::db_repository::DbCommandRepository;
use super::executors::{
  CloseCommandExecutor, MusicCommandExecutor, OpenCommandExecutor, OtherCommandExecutor,
  ProgrammaticCommandExecutor,
};
use super::types::{CommandExecutor, CommandRepository, CommandValidator};
use super::validator::CommandValidatorImpl;

pub struct CommandService {
  pub repository: Arc<dyn CommandRepository>,
  pub executors: HashMap<String, Arc<dyn CommandExecutor>>,
  pub validator: Arc<dyn CommandValidator>,
  pub commands_cache: Mutex<Vec<Command>>,
  pub app_handle: AppHandle,
  pub logger: Logger,
}

impl CommandService {
  pub fn new(
    app_handle: AppHandle,
    logger: Logger,
    base_crud_service: Arc<BaseCrudService>,
  ) -> Self {
    let repository = Arc::new(DbCommandRepository::new(base_crud_service));
    let validator = Arc::new(CommandValidatorImpl);

    let mut executors = HashMap::new();
    executors.insert(
      "open".to_string(),
      Arc::new(OpenCommandExecutor) as Arc<dyn CommandExecutor>,
    );
    executors.insert(
      "close".to_string(),
      Arc::new(CloseCommandExecutor) as Arc<dyn CommandExecutor>,
    );
    executors.insert(
      "other".to_string(),
      Arc::new(OtherCommandExecutor) as Arc<dyn CommandExecutor>,
    );
    executors.insert(
      "programmatic".to_string(),
      Arc::new(ProgrammaticCommandExecutor) as Arc<dyn CommandExecutor>,
    );
    executors.insert(
      "music".to_string(),
      Arc::new(MusicCommandExecutor) as Arc<dyn CommandExecutor>,
    );

    Self {
      repository,
      executors,
      validator,
      commands_cache: Mutex::new(Vec::new()),
      app_handle,
      logger,
    }
  }

  pub async fn initialize(&self) -> Result<(), String> {
    self
      .logger
      .debug("Command Service: Starting initialization");

    let commands = self.repository.load_commands().await?;
    let command_count = commands.len();
    *self.commands_cache.lock_result()? = commands;

    self.logger.success(&format!(
      "Command Service: Initialized with {} commands",
      command_count
    ));

    Ok(())
  }

  pub fn get_commands(&self) -> Vec<Command> {
    let commands = match self.commands_cache.lock_result() {
      Ok(guard) => guard.clone(),
      Err(_) => return Vec::new(),
    };
    self.logger.debug(&format!(
      "Command Service: Retrieved {} commands from cache",
      commands.len()
    ));
    commands
  }

  pub fn get_command_by_id(&self, id: &str) -> Option<Command> {
    self.logger.debug(&format!(
      "Command Service: Retrieving command with ID {}",
      id
    ));
    let command = match self.commands_cache.lock_result() {
      Ok(guard) => guard.iter().find(|c| c.id == id).cloned(),
      Err(_) => None,
    };

    match &command {
      Some(cmd) => {
        self.logger.success(&format!(
          "Command Service: Found command '{}' with ID {}",
          cmd.name, id
        ));
      }
      None => {
        self.logger.warn(&format!(
          "Command Service: Command not found with ID {}",
          id
        ));
      }
    }

    command
  }

  pub async fn reload_commands(&self) -> Result<(), String> {
    self
      .logger
      .debug("Command Service: Reloading commands from repository");
    let commands = self.repository.load_commands().await?;
    let command_count = commands.len();
    *self.commands_cache.lock_result()? = commands;

    self.logger.success(&format!(
      "Command Service: Successfully reloaded {} commands from repository",
      command_count
    ));

    let _ = self.app_handle.emit(
      "CommandsReloaded",
      serde_json::json!({
          "command_count": command_count
      }),
    );
    Ok(())
  }

  pub async fn validate_command(&self, command: &Command) -> Result<(), Vec<String>> {
    self.logger.debug(&format!(
      "Command Service: Validating command '{}'",
      command.name
    ));
    match self.validator.validate_command(command).await {
      Ok(()) => {
        self.logger.success(&format!(
          "Command Service: Successfully validated command '{}'",
          command.name
        ));
        Ok(())
      }
      Err(errors) => {
        self.logger.error(&format!(
          "Command Service: Validation failed for command '{}': {}",
          command.name,
          errors.join(", ")
        ));
        Err(errors)
      }
    }
  }

  pub async fn save_all_commands(&self, commands: Vec<Command>) -> Result<(), String> {
    self.logger.debug(&format!(
      "Command Service: Saving all {} commands",
      commands.len()
    ));

    if let Err(e) = self.repository.save_commands(&commands).await {
      self.logger.error(&format!(
        "Command Service: Failed to save all commands: {}",
        e
      ));
      return Err(e);
    }

    *self.commands_cache.lock_result()? = commands.clone();

    self.logger.success(&format!(
      "Command Service: Successfully saved all {} commands",
      commands.len()
    ));
    Ok(())
  }

  pub fn get_executor(&self, command_type: &str) -> Option<Arc<dyn CommandExecutor>> {
    self.executors.get(command_type).cloned()
  }

  pub fn get_app_handle(&self) -> &AppHandle {
    &self.app_handle
  }

  pub fn get_logger(&self) -> &Logger {
    &self.logger
  }
}
