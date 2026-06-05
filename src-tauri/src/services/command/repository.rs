use async_trait::async_trait;
use serde_json::{from_str, to_string};
use tauri::AppHandle;

use crate::helpers::file::FileHelper;
use crate::models::command::Command;

use super::presets::getProgrammaticCommands;
use super::types::CommandRepository;

pub struct FileCommandRepository {
  app_handle: AppHandle,
}

#[async_trait]
impl CommandRepository for FileCommandRepository {
  async fn load_commands(&self) -> Result<Vec<Command>, String> {
    match FileHelper::load_commandsFromFile(&self.app_handle) {
      Ok(jsonString) => {
        let mut commands: Vec<Command> =
          from_str(&jsonString).map_err(|e| format!("Failed to parse commands JSON: {}", e))?;

        let programmatic_commands = getProgrammaticCommands();
        for progCmd in &programmatic_commands {
          let exists = commands.iter().any(|c| c.id == progCmd.id);
          if !exists {
            commands.push(progCmd.clone());
          }
        }

        Ok(commands)
      }
      Err(_) => Ok(getProgrammaticCommands()),
    }
  }

  async fn saveCommands(&self, commands: &[Command]) -> Result<(), String> {
    let jsonStr =
      to_string(commands).map_err(|e| format!("Failed to serialize commands: {}", e))?;

    FileHelper::save_commands_to_file(&self.app_handle, &jsonStr)
      .map_err(|e| format!("Failed to save commands to file: {}", e))
  }
}

impl FileCommandRepository {
  pub fn new(app_handle: AppHandle) -> Self {
    Self { app_handle }
  }
}
