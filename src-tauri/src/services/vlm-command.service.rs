use std::process::Command;
use tauri::{AppHandle, Emitter};

use crate::models::response::{Response, Status};
use crate::utils::debug_logger::Logger;

pub struct VlmCommandService {
  app_handle: Option<AppHandle>,
  logger: Logger,
}

impl VlmCommandService {
  pub fn new(app_handle: Option<AppHandle>, logger: Logger) -> Self {
    VlmCommandService { app_handle, logger }
  }

  pub async fn execute_command(&self, command: &str) -> Response {
    self.logger.debug(&format!(
      "VLM Command Service: Starting command execution with input: {}",
      &command[..std::cmp::min(command.len(), 100)]
    ));

    let cleaned_command = self.extract_command(command);

    if cleaned_command.is_empty() {
      self
        .logger
        .error("VLM Command Service: No executable command found in response");
      return Response::error(
        Status::Error,
        "No executable command found in response".to_string(),
      );
    }

    self.logger.debug(&format!(
      "VLM Command Service: Extracted command: {}",
      cleaned_command
    ));

    let result = self.run_command(&cleaned_command).await;

    match result {
      Ok(output) => {
        if let Some(handle) = &self.app_handle {
          let _ = handle.emit(
            "VlmCommandExecuted",
            serde_json::json!({
              "command": &cleaned_command,
              "output": &output,
              "status": "success"
            }),
          );
        }

        self.logger.success(&format!(
          "VLM Command Service: Successfully executed command: {}",
          cleaned_command
        ));

        Response::success(
          format!("Command executed successfully: {}", cleaned_command),
          serde_json::to_value(output).unwrap(),
        )
      }
      Err(e) => {
        if let Some(handle) = &self.app_handle {
          let _ = handle.emit(
            "VlmCommandExecuted",
            serde_json::json!({
              "command": &cleaned_command,
              "error": &e,
              "status": "error"
            }),
          );
        }

        self.logger.error(&format!(
          "VLM Command Service: Command execution failed: {}",
          e
        ));

        Response::error(Status::Error, format!("Command execution failed: {}", e))
      }
    }
  }

  fn extract_command(&self, ai_response: &str) -> String {
    let lines: Vec<&str> = ai_response.lines().collect();

    for line in lines {
      let trimmed = line.trim();
      if trimmed.starts_with("execute: ")
        || trimmed.starts_with("command: ")
        || trimmed.starts_with("run: ")
        || trimmed.starts_with("system: ")
        || trimmed.starts_with("shell: ")
      {
        let command = trimmed
          .trim_start_matches("execute: ")
          .trim_start_matches("command: ")
          .trim_start_matches("run: ")
          .trim_start_matches("system: ")
          .trim_start_matches("shell: ")
          .trim();
        return command.to_string();
      }

      let lower_command = trimmed.to_lowercase();
      if lower_command.starts_with("open ")
        || lower_command.starts_with("launch ")
        || lower_command.starts_with("start ")
        || lower_command.starts_with("close ")
        || lower_command.starts_with("quit ")
        || lower_command.starts_with("kill ")
        || lower_command.starts_with("terminate ")
      {
        return trimmed.to_string();
      }
    }

    String::new()
  }

  async fn run_command(&self, command: &str) -> Result<String, String> {
    let parts: Vec<&str> = command.split_whitespace().collect();
    if parts.is_empty() {
      return Err("Empty command".to_string());
    }

    let cmd_name = parts[0];

    let allowed_commands = [
      "open",
      "xdg-open",
      "start",
      "explorer",
      "cmd",
      "powershell",
      "osascript",
      "system_profiler",
    ];
    let cmd_name_lower = cmd_name.to_lowercase();

    if !allowed_commands.iter().any(|&c| c == cmd_name_lower) {
      return Err(format!(
        "Command '{}' is not allowed for execution",
        cmd_name
      ));
    }

    let cmd_args: Vec<&str> = parts[1..].to_vec();

    let output = Command::new(cmd_name)
      .args(&cmd_args)
      .output()
      .map_err(|e| format!("Failed to execute command: {}", e))?;

    let stdout = String::from_utf8(output.stdout)
      .map_err(|e| format!("Failed to parse command output: {}", e))?;

    Ok(stdout)
  }
}
