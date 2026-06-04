use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::models::{
  command::{Command, TriggerPhrase},
  voice_config::Language,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct CommandExecutionResult {
  pub success: bool,
  pub message: String,
  pub commandId: String,
  pub executionTimeMs: u64,
}

#[async_trait]
#[allow(non_snake_case)]
pub trait CommandExecutor: Send + Sync {
  async fn execute(
    &self,
    command: &Command,
    appHandle: &AppHandle,
  ) -> Result<CommandExecutionResult, String>;
  fn canExecute(&self, commandType: &str) -> bool;
  fn supportedPlatforms(&self) -> Vec<&'static str>;
}

#[async_trait]
#[allow(non_snake_case)]
pub trait CommandRepository: Send + Sync {
  async fn loadCommands(&self) -> Result<Vec<Command>, String>;
  async fn saveCommands(&self, commands: &[Command]) -> Result<(), String>;
}

#[async_trait]
#[allow(non_snake_case)]
pub trait CommandValidator: Send + Sync {
  async fn validateCommand(&self, command: &Command) -> Result<(), Vec<String>>;
  async fn validateTriggerPhrase(&self, phrase: &TriggerPhrase) -> Result<(), String>;
}

#[allow(non_snake_case)]
pub struct CommandExecutionContext {
  pub appHandle: AppHandle,
  pub language: Language,
  pub voiceInput: String,
}
