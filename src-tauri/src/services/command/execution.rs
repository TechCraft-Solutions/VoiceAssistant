use tauri::Emitter;

use crate::errors::MutexResult;
use crate::helpers::common::CommonHelper;
use crate::models::command::Command;
use crate::services::command::types::{CommandExecutionContext, CommandExecutionResult};

use super::service::CommandService;

impl CommandService {
  async fn execute_command_internal(
    &self,
    command: &Command,
    context: &CommandExecutionContext,
    log_prefix: &str,
  ) -> Option<CommandExecutionResult> {
    if let Some(executor) = self.executors.get(&command.command_type) {
      match executor.execute(command, &context.app_handle).await {
        Ok(result) => {
          self.logger.success(&format!(
            "Command Service: Successfully executed {}'{}', success: {}",
            log_prefix, command.name, result.success
          ));
          Some(result)
        }
        Err(e) => {
          self.logger.error(&format!(
            "Command Service: Failed to execute {}'{}': {}",
            log_prefix, command.name, e
          ));
          let common_helper = CommonHelper::new(self.logger.clone());
          common_helper.emit_user_error(
            &context.app_handle,
            "Failed to execute the command. Please check the command configuration and try again.",
          );
          let _ = context.app_handle.emit(
            "CommandExecutionError",
            serde_json::json!({
              "command_id": command.id,
              "error": e
            }),
          );
          Some(CommandExecutionResult {
            success: false,
            message: "Command execution failed".to_string(),
            command_id: command.id.clone(),
            execution_time_ms: 0,
          })
        }
      }
    } else {
      self.logger.error(&format!(
        "Command Service: No executor found for command type: {}",
        command.command_type
      ));
      let _ = self.app_handle.emit(
        "CommandExecutionError",
        serde_json::json!({
          "command_id": command.id,
          "error": format!("No executor found for command type: {}", command.command_type),
        }),
      );
      Some(CommandExecutionResult {
        success: false,
        message: "No executor found".to_string(),
        command_id: command.id.clone(),
        execution_time_ms: 0,
      })
    }
  }

  pub async fn execute_specific_command(
    &self,
    command: &Command,
    context: CommandExecutionContext,
  ) -> Option<CommandExecutionResult> {
    self
      .execute_command_internal(command, &context, "specific command ")
      .await
  }

  pub async fn execute_multiple_commands(
    &self,
    commands: &[Command],
    context: &CommandExecutionContext,
  ) -> Vec<CommandExecutionResult> {
    let mut results = Vec::with_capacity(commands.len());

    for command in commands {
      if let Some(result) = self
        .execute_command_internal(command, context, "command ")
        .await
      {
        results.push(result);
      }
    }

    results
  }

  pub async fn add_command(&self, mut command: Command) -> Result<Command, Vec<String>> {
    self.logger.debug(&format!(
      "Command Service: Adding new command '{}'",
      command.name
    ));
    self.validator.validate_command(&command).await?;

    command.name = command.name.trim().to_string();
    command.target = command.target.trim().to_string();
    command.command_type = command.command_type.trim().to_string();

    for phrase in &mut command.trigger_phrases {
      phrase.phrase = phrase.phrase.trim().to_lowercase();
    }

    let mut commands = self.commands_cache.lock_result()?.clone();
    commands.push(command.clone());

    if let Err(e) = self.repository.save_commands(&commands).await {
      self.logger.error(&format!(
        "Command Service: Failed to save commands after adding '{}': {}",
        command.name, e
      ));
      return Err(vec![e]);
    }
    *self.commands_cache.lock_result()? = commands;

    self.logger.success(&format!(
      "Command Service: Successfully added command '{}' with ID {}",
      command.name, command.id
    ));

    let _ = self.app_handle.emit(
      "CommandAdded",
      serde_json::json!({
        "command_id": command.id,
        "command_name": command.name
      }),
    );

    Ok(command)
  }

  pub async fn update_command(&self, updated_command: Command) -> Result<(), Vec<String>> {
    self.logger.debug(&format!(
      "Command Service: Updating command '{}' with ID {}",
      updated_command.name, updated_command.id
    ));
    self.validator.validate_command(&updated_command).await?;

    let mut commands = self.commands_cache.lock_result()?.clone();

    if let Some(index) = commands.iter().position(|c| c.id == updated_command.id) {
      if commands[index].is_programmatic {
        self.logger.warn(&format!(
          "Command Service: Attempted to update programmatic command '{}' with ID {}",
          updated_command.name, updated_command.id
        ));
        return Err(vec!["Cannot modify programmatic commands".to_string()]);
      }

      commands[index] = updated_command.clone();
      if let Err(e) = self.repository.save_commands(&commands).await {
        self.logger.error(&format!(
          "Command Service: Failed to save commands after updating '{}': {}",
          updated_command.name, e
        ));
        return Err(vec![e]);
      }
      *self.commands_cache.lock_result()? = commands;

      self.logger.success(&format!(
        "Command Service: Successfully updated command '{}' with ID {}",
        updated_command.name, updated_command.id
      ));

      let _ = self.app_handle.emit(
        "CommandUpdated",
        serde_json::json!({
          "command_id": updated_command.id
        }),
      );

      Ok(())
    } else {
      self.logger.error(&format!(
        "Command Service: Command not found for update with ID {}",
        updated_command.id
      ));
      Err(vec!["Command not found".to_string()])
    }
  }

  pub async fn delete_command(&self, command_id: &str) -> Result<(), String> {
    self.logger.debug(&format!(
      "Command Service: Deleting command with ID {}",
      command_id
    ));
    let mut commands = self.commands_cache.lock_result()?.clone();

    if let Some(index) = commands.iter().position(|c| c.id == command_id) {
      let command_name = commands[index].name.clone();
      if commands[index].is_programmatic {
        self.logger.warn(&format!(
          "Command Service: Attempted to delete programmatic command '{}' with ID {}",
          command_name, command_id
        ));
        return Err("Cannot delete programmatic commands".to_string());
      }

      commands.remove(index);
      if let Err(e) = self.repository.save_commands(&commands).await {
        self.logger.error(&format!(
          "Command Service: Failed to save commands after deleting '{}': {}",
          command_name, e
        ));
        return Err(e);
      }
      *self.commands_cache.lock_result()? = commands;

      self.logger.success(&format!(
        "Command Service: Successfully deleted command '{}'",
        command_name
      ));

      let _ = self.app_handle.emit(
        "CommandDeleted",
        serde_json::json!({
          "command_id": command_id
        }),
      );

      Ok(())
    } else {
      self.logger.error(&format!(
        "Command Service: Command not found for deletion with ID {}",
        command_id
      ));
      Err("Command not found".to_string())
    }
  }
}
