use async_trait::async_trait;
use serde_json::{from_str, to_string};
use tauri::AppHandle;

use crate::helpers::file::FileHelper;
use crate::models::command::Command;

use super::presets::getProgrammaticCommands;
use super::types::CommandRepository;

#[allow(non_snake_case)]
pub struct FileCommandRepository {
  appHandle: AppHandle,
}

#[async_trait]
#[allow(non_snake_case)]
impl CommandRepository for FileCommandRepository {
  #[allow(non_snake_case)]
  async fn loadCommands(&self) -> Result<Vec<Command>, String> {
    match FileHelper::loadCommandsFromFile(&self.appHandle) {
      Ok(jsonString) => {
        let mut commands: Vec<Command> =
          from_str(&jsonString).map_err(|e| format!("Failed to parse commands JSON: {}", e))?;

        let programmaticCommands = getProgrammaticCommands();
        for progCmd in &programmaticCommands {
          if let Some(existing) = commands.iter_mut().find(|c| c.id == progCmd.id) {
            *existing = progCmd.clone();
          } else {
            commands.push(progCmd.clone());
          }
        }

        Ok(commands)
      }
      Err(_) => Ok(getProgrammaticCommands()),
    }
  }

  #[allow(non_snake_case)]
  async fn saveCommands(&self, commands: &[Command]) -> Result<(), String> {
    let jsonStr =
      to_string(commands).map_err(|e| format!("Failed to serialize commands: {}", e))?;

    FileHelper::saveCommandsToFile(&self.appHandle, &jsonStr)
      .map_err(|e| format!("Failed to save commands to file: {}", e))
  }
}

#[allow(non_snake_case)]
impl FileCommandRepository {
  pub fn new(appHandle: AppHandle) -> Self {
    Self { appHandle }
  }
}
