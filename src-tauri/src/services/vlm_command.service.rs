/* sys lib */
use std::process::Command;
use tauri::{AppHandle, Emitter};

/* models */
use crate::models::response::Response;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[allow(non_snake_case)]
pub struct VlmCommandService {
  app_handle: Option<AppHandle>,
  logger: Option<Logger>,
}

impl VlmCommandService {
  #[allow(non_snake_case)]
  pub fn new(app_handle: Option<AppHandle>) -> Self {
    VlmCommandService {
      app_handle,
      logger: None,
    }
  }

  #[allow(non_snake_case)]
  pub fn setLogger(&mut self, logger: Logger) {
    self.logger = Some(logger);
  }

  #[allow(non_snake_case)]
  pub async fn executeCommand(&self, command: &str) -> Response {
    if let Some(ref logger) = self.logger {
      logger.debug(&format!(
        "VLM Command Service: Starting command execution with input: {}",
        &command[..std::cmp::min(command.len(), 100)]
      ));
    }

    let cleanedCommand = self.extractCommand(command);

    if cleanedCommand.is_empty() {
      if let Some(ref logger) = self.logger {
        logger.error("VLM Command Service: No executable command found in response");
      }
      return Response::error("No executable command found in response".to_string());
    }

    if let Some(ref logger) = self.logger {
      logger.debug(&format!(
        "VLM Command Service: Extracted command: {}",
        cleanedCommand
      ));
    }

    let result = self.runCommand(&cleanedCommand).await;

    match result {
      Ok(output) => {
        if let Some(handle) = &self.app_handle {
          let _ = handle.emit(
            "VlmCommandExecuted",
            serde_json::json!({
              "command": &cleanedCommand,
              "output": &output,
              "status": "success"
            }),
          );
        }

        if let Some(ref logger) = self.logger {
          logger.success(&format!(
            "VLM Command Service: Successfully executed command: {}",
            cleanedCommand
          ));
        }

        Response::success(
          format!("Command executed successfully: {}", cleanedCommand),
          serde_json::to_value(output).unwrap(),
        )
      }
      Err(e) => {
        if let Some(handle) = &self.app_handle {
          let _ = handle.emit(
            "VlmCommandExecuted",
            serde_json::json!({
              "command": &cleanedCommand,
              "error": &e,
              "status": "error"
            }),
          );
        }

        if let Some(ref logger) = self.logger {
          logger.error(&format!(
            "VLM Command Service: Command execution failed: {}",
            e
          ));
        }

        Response::error(format!("Command execution failed: {}", e))
      }
    }
  }

  #[allow(non_snake_case)]
  fn extractCommand(&self, ai_response: &str) -> String {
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

      let lowerCommand = trimmed.to_lowercase();
      if lowerCommand.starts_with("open ")
        || lowerCommand.starts_with("launch ")
        || lowerCommand.starts_with("start ")
        || lowerCommand.starts_with("close ")
        || lowerCommand.starts_with("quit ")
        || lowerCommand.starts_with("kill ")
        || lowerCommand.starts_with("terminate ")
      {
        return trimmed.to_string();
      }
    }

    String::new()
  }

  #[allow(non_snake_case)]
  async fn runCommand(&self, command: &str) -> Result<String, String> {
    let parts: Vec<&str> = command.split_whitespace().collect();
    if parts.is_empty() {
      return Err("Empty command".to_string());
    }

    let cmdName = parts[0];

    let allowedCommands = [
      "open",
      "xdg-open",
      "start",
      "explorer",
      "cmd",
      "powershell",
      "osascript",
      "system_profiler",
    ];
    let cmdNameLower = cmdName.to_lowercase();

    if !allowedCommands.iter().any(|&c| c == cmdNameLower) {
      return Err(format!(
        "Command '{}' is not allowed for execution",
        cmdName
      ));
    }

    let cmdArgs: Vec<&str> = parts[1..].to_vec();

    let output = Command::new(cmdName)
      .args(&cmdArgs)
      .output()
      .map_err(|e| format!("Failed to execute command: {}", e))?;

    let stdout = String::from_utf8(output.stdout)
      .map_err(|e| format!("Failed to parse command output: {}", e))?;

    Ok(stdout)
  }
}
