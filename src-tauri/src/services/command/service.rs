use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use regex::Regex;
use tauri::{AppHandle, Emitter};

use crate::helpers::{common::CommonHelper, debug_logger::Logger};
use crate::models::command::{Command, TriggerPhrase};

use super::executors::{
  CloseCommandExecutor, MusicCommandExecutor, OpenCommandExecutor, OtherCommandExecutor,
  ProgrammaticCommandExecutor,
};
use super::repository::FileCommandRepository;
use super::types::{
  CommandExecutionContext, CommandExecutionResult, CommandExecutor, CommandRepository,
  CommandValidator,
};
use super::validator::CommandValidatorImpl;

#[allow(non_snake_case)]
pub struct CommandService {
  repository: Arc<dyn CommandRepository>,
  executors: HashMap<String, Arc<dyn CommandExecutor>>,
  validator: Arc<dyn CommandValidator>,
  commandsCache: Mutex<Vec<Command>>,
  appHandle: AppHandle,
  logger: Logger,
}

#[allow(non_snake_case)]
impl CommandService {
  pub fn new(appHandle: AppHandle, logger: Logger) -> Self {
    let repository = Arc::new(FileCommandRepository::new(appHandle.clone()));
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
      commandsCache: Mutex::new(Vec::new()),
      appHandle,
      logger,
    }
  }

  pub async fn initialize(&self) -> Result<(), String> {
    self
      .logger
      .debug("Command Service: Starting initialization");

    let commands = self.repository.loadCommands().await?;
    let commandCount = commands.len();
    *self.commandsCache.lock().unwrap() = commands;

    self.logger.success(&format!(
      "Command Service: Initialized with {} commands",
      commandCount
    ));

    Ok(())
  }

  async fn executeCommandInternal(
    &self,
    command: &Command,
    context: &CommandExecutionContext,
    logPrefix: &str,
  ) -> Option<CommandExecutionResult> {
    if let Some(executor) = self.executors.get(&command.commandType) {
      match executor.execute(command, &context.appHandle).await {
        Ok(result) => {
          self.logger.success(&format!(
            "Command Service: Successfully executed {}'{}', success: {}",
            logPrefix, command.name, result.success
          ));
          Some(result)
        }
        Err(e) => {
          self.logger.error(&format!(
            "Command Service: Failed to execute {}'{}': {}",
            logPrefix, command.name, e
          ));
          println!("Command execution error: {}", e);
          CommonHelper::emitUserError(
            &context.appHandle,
            "Failed to execute the command. Please check the command configuration and try again.",
          );
          let _ = context.appHandle.emit(
            "CommandExecutionError",
            serde_json::json!({
              "commandId": command.id,
              "error": e
            }),
          );
          Some(CommandExecutionResult {
            success: false,
            message: "Command execution failed".to_string(),
            commandId: command.id.clone(),
            executionTimeMs: 0,
          })
        }
      }
    } else {
      self.logger.error(&format!(
        "Command Service: No executor found for command type: {}",
        command.commandType
      ));
      println!(
        "No executor found for command type: {}",
        command.commandType
      );
      let _ = self.appHandle.emit(
        "CommandExecutionError",
        serde_json::json!({
          "commandId": command.id,
          "error": format!("No executor found for command type: {}", command.commandType),
        }),
      );
      Some(CommandExecutionResult {
        success: false,
        message: "No executor found".to_string(),
        commandId: command.id.clone(),
        executionTimeMs: 0,
      })
    }
  }

  pub async fn executeSpecificCommand(
    &self,
    command: &Command,
    context: CommandExecutionContext,
  ) -> Option<CommandExecutionResult> {
    self
      .executeCommandInternal(command, &context, "specific command ")
      .await
  }

  pub async fn executeMultipleCommands(
    &self,
    commands: &[Command],
    context: &CommandExecutionContext,
  ) -> Vec<CommandExecutionResult> {
    let mut results = Vec::with_capacity(commands.len());

    for command in commands {
      if let Some(result) = self
        .executeCommandInternal(command, context, "command ")
        .await
      {
        results.push(result);
      }
    }

    results
  }

  pub fn findCommandsByPhrases(
    &self,
    voiceInput: &str,
    context: &CommandExecutionContext,
  ) -> (Vec<Command>, Vec<Command>) {
    let commands = self.commandsCache.lock().unwrap();
    let mut programmaticCommands = Vec::new();
    let mut regularCommands = Vec::new();
    let voiceLower = voiceInput.to_lowercase();

    for command in commands.iter() {
      if !command.enabled {
        continue;
      }

      for phrase in &command.triggerPhrases {
        if phrase.language == context.language
          && self.matchesPhraseOptimized(&phrase.phrase, &voiceLower)
        {
          let mut commandClone = command.clone();
          self.applyMessageReplacementOptimized(&mut commandClone, phrase, &voiceLower);

          if command.isProgrammatic {
            programmaticCommands.push(commandClone);
          } else {
            regularCommands.push(commandClone);
          }
          break;
        }
      }
    }

    (programmaticCommands, regularCommands)
  }

  fn matchesPhraseOptimized(&self, phrase: &str, voiceLower: &str) -> bool {
    if voiceLower.is_empty() || phrase.is_empty() {
      return false;
    }

    if let Some(placeholderPos) = phrase.find("${message}") {
      let prefix = &phrase[..placeholderPos];
      if prefix.is_empty() {
        return voiceLower.len() > placeholderPos;
      }

      let prefixLower = prefix.to_lowercase();
      voiceLower.starts_with(&prefixLower) && voiceLower.len() > prefixLower.len()
    } else {
      let pattern = format!(r"\b{}\b", regex::escape(&phrase.to_lowercase()));
      if let Ok(re) = Regex::new(&pattern) {
        re.is_match(voiceLower)
      } else {
        false
      }
    }
  }

  fn applyMessageReplacementOptimized(
    &self,
    command: &mut Command,
    phrase: &TriggerPhrase,
    voiceLower: &str,
  ) {
    if let Some(placeholderPos) = phrase.phrase.find("${message}") {
      let prefix = &phrase.phrase[..placeholderPos];
      let prefixLower = prefix.to_lowercase();

      if voiceLower.starts_with(&prefixLower) && voiceLower.len() > prefixLower.len() {
        let messageValue = voiceLower[prefixLower.len()..].to_string();
        command.target = command.target.replace("${message}", &messageValue);
      }
    }
  }

  pub async fn addCommand(&self, mut command: Command) -> Result<Command, Vec<String>> {
    self.logger.debug(&format!(
      "Command Service: Adding new command '{}'",
      command.name
    ));
    self.validator.validateCommand(&command).await?;

    command.name = command.name.trim().to_string();
    command.target = command.target.trim().to_string();
    command.commandType = command.commandType.trim().to_string();

    for phrase in &mut command.triggerPhrases {
      phrase.phrase = phrase.phrase.trim().to_lowercase();
    }

    let mut commands = self.commandsCache.lock().unwrap().clone();
    commands.push(command.clone());

    if let Err(e) = self.repository.saveCommands(&commands).await {
      self.logger.error(&format!(
        "Command Service: Failed to save commands after adding '{}': {}",
        command.name, e
      ));
      return Err(vec![e]);
    }
    *self.commandsCache.lock().unwrap() = commands;

    self.logger.success(&format!(
      "Command Service: Successfully added command '{}' with ID {}",
      command.name, command.id
    ));

    let _ = self.appHandle.emit(
      "CommandAdded",
      serde_json::json!({
        "commandId": command.id,
        "commandName": command.name
      }),
    );

    Ok(command)
  }

  pub async fn updateCommand(&self, updatedCommand: Command) -> Result<(), Vec<String>> {
    self.logger.debug(&format!(
      "Command Service: Updating command '{}' with ID {}",
      updatedCommand.name, updatedCommand.id
    ));
    self.validator.validateCommand(&updatedCommand).await?;

    let mut commands = self.commandsCache.lock().unwrap().clone();

    if let Some(index) = commands.iter().position(|c| c.id == updatedCommand.id) {
      if commands[index].isProgrammatic {
        self.logger.warn(&format!(
          "Command Service: Attempted to update programmatic command '{}' with ID {}",
          updatedCommand.name, updatedCommand.id
        ));
        return Err(vec!["Cannot modify programmatic commands".to_string()]);
      }

      commands[index] = updatedCommand.clone();
      if let Err(e) = self.repository.saveCommands(&commands).await {
        self.logger.error(&format!(
          "Command Service: Failed to save commands after updating '{}': {}",
          updatedCommand.name, e
        ));
        return Err(vec![e]);
      }
      *self.commandsCache.lock().unwrap() = commands;

      self.logger.success(&format!(
        "Command Service: Successfully updated command '{}' with ID {}",
        updatedCommand.name, updatedCommand.id
      ));

      let _ = self.appHandle.emit(
        "CommandUpdated",
        serde_json::json!({
          "commandId": updatedCommand.id
        }),
      );

      Ok(())
    } else {
      self.logger.error(&format!(
        "Command Service: Command not found for update with ID {}",
        updatedCommand.id
      ));
      Err(vec!["Command not found".to_string()])
    }
  }

  pub async fn deleteCommand(&self, commandId: &str) -> Result<(), String> {
    self.logger.debug(&format!(
      "Command Service: Deleting command with ID {}",
      commandId
    ));
    let mut commands = self.commandsCache.lock().unwrap().clone();

    if let Some(index) = commands.iter().position(|c| c.id == commandId) {
      let commandName = commands[index].name.clone();
      if commands[index].isProgrammatic {
        self.logger.warn(&format!(
          "Command Service: Attempted to delete programmatic command '{}' with ID {}",
          commandName, commandId
        ));
        return Err("Cannot delete programmatic commands".to_string());
      }

      commands.remove(index);
      if let Err(e) = self.repository.saveCommands(&commands).await {
        self.logger.error(&format!(
          "Command Service: Failed to save commands after deleting '{}': {}",
          commandName, e
        ));
        return Err(e);
      }
      *self.commandsCache.lock().unwrap() = commands;

      self.logger.success(&format!(
        "Command Service: Successfully deleted command '{}' with ID {}",
        commandName, commandId
      ));

      let _ = self.appHandle.emit(
        "CommandDeleted",
        serde_json::json!({
          "commandId": commandId
        }),
      );

      Ok(())
    } else {
      self.logger.error(&format!(
        "Command Service: Command not found for deletion with ID {}",
        commandId
      ));
      Err("Command not found".to_string())
    }
  }

  pub fn getCommands(&self) -> Vec<Command> {
    let commands = self.commandsCache.lock().unwrap().clone();
    self.logger.debug(&format!(
      "Command Service: Retrieved {} commands from cache",
      commands.len()
    ));
    commands
  }

  pub fn getCommandById(&self, id: &str) -> Option<Command> {
    self.logger.debug(&format!(
      "Command Service: Retrieving command with ID {}",
      id
    ));
    let command = self
      .commandsCache
      .lock()
      .unwrap()
      .iter()
      .find(|c| c.id == id)
      .cloned();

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

  pub async fn reloadCommands(&self) -> Result<(), String> {
    self
      .logger
      .debug("Command Service: Reloading commands from repository");
    let commands = self.repository.loadCommands().await?;
    let commandCount = commands.len();
    *self.commandsCache.lock().unwrap() = commands;

    self.logger.success(&format!(
      "Command Service: Successfully reloaded {} commands from repository",
      commandCount
    ));

    let _ = self.appHandle.emit(
      "CommandsReloaded",
      serde_json::json!({
        "commandCount": commandCount
      }),
    );
    Ok(())
  }

  pub async fn validateCommand(&self, command: &Command) -> Result<(), Vec<String>> {
    self.logger.debug(&format!(
      "Command Service: Validating command '{}'",
      command.name
    ));
    match self.validator.validateCommand(command).await {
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

  pub async fn saveAllCommands(&self, commands: Vec<Command>) -> Result<(), String> {
    self.logger.debug(&format!(
      "Command Service: Saving all {} commands",
      commands.len()
    ));

    if let Err(e) = self.repository.saveCommands(&commands).await {
      self.logger.error(&format!(
        "Command Service: Failed to save all commands: {}",
        e
      ));
      return Err(e);
    }

    *self.commandsCache.lock().unwrap() = commands.clone();

    self.logger.success(&format!(
      "Command Service: Successfully saved all {} commands",
      commands.len()
    ));
    Ok(())
  }
}
