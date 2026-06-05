use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::models::{
  command::{Command, TriggerPhrase},
  voice_config::Language,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandExecutionResult {
  pub success: bool,
  pub message: String,
  pub command_id: String,
  pub execution_time_ms: u64,
}

#[async_trait]
pub trait CommandExecutor: Send + Sync {
  async fn execute(
    &self,
    command: &Command,
    app_handle: &AppHandle,
  ) -> Result<CommandExecutionResult, String>;
  fn can_execute(&self, command_type: &str) -> bool;
  fn supportedPlatforms(&self) -> Vec<&'static str>;
}

#[async_trait]
pub trait CommandRepository: Send + Sync {
  async fn load_commands(&self) -> Result<Vec<Command>, String>;
  async fn saveCommands(&self, commands: &[Command]) -> Result<(), String>;
}

#[async_trait]
pub trait CommandValidator: Send + Sync {
  async fn validate_command(&self, command: &Command) -> Result<(), Vec<String>>;
  async fn validateTriggerPhrase(&self, phrase: &TriggerPhrase) -> Result<(), String>;
}

pub struct CommandExecutionContext {
  pub app_handle: AppHandle,
  pub language: Language,
  pub voice_input: String,
}
