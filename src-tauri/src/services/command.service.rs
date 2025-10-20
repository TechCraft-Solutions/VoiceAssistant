/* sys lib */
use serde_json::{from_str, to_value, Value};
use std::process::Command as OsCommand;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter};

/* helpers */
use crate::helpers::file::FileHelper;

/* models */
use crate::models::{
  command::Command,
  response::{Response, Status},
};

#[allow(non_snake_case)]
pub struct CommandService {
  commands: Mutex<Vec<Command>>,
  appHandle: AppHandle,
}

impl CommandService {
  #[allow(non_snake_case)]
  pub fn new(appHandle: AppHandle) -> Self {
    let executor = CommandService {
      commands: Mutex::new(Vec::new()),
      appHandle,
    };
    executor.reloadCommands();
    executor
  }

  #[allow(non_snake_case)]
  pub fn reloadCommands(&self) {
    let mut commandsLock = self.commands.lock().unwrap();
    *commandsLock = match FileHelper::loadCommandsFromFile(&self.appHandle) {
      Ok(jsonString) => match from_str(&jsonString) {
        Ok(cmds) => cmds,
        Err(e) => {
          eprintln!("Failed to parse commands from JSON during reload: {}", e);
          Vec::new()
        }
      },
      Err(e) => {
        eprintln!("Failed to load commands from file during reload: {}", e);
        Vec::new()
      }
    };
  }

  #[allow(non_snake_case)]
  pub fn setCommands(&self, newCommands: Vec<Command>) {
    let mut commands = self.commands.lock().unwrap();
    *commands = newCommands;
  }

  #[allow(non_snake_case)]
  pub fn saveCommands(&self, app: AppHandle, commands: String) -> Response {
    match FileHelper::saveCommandsToFile(&app, &commands) {
      Ok(_) => {
        self.reloadCommands();
        let response = Response::new(
          Status::Success,
          "Commands saved and reloaded successfully.".to_string(),
          Value::Null,
        );
        let _ = app.emit("ResponseNotification", response.clone());
        response
      }
      Err(e) => {
        let response = Response::new(
          Status::Error,
          format!("Failed to save commands: {}", e),
          Value::Null,
        );
        let _ = app.emit("ResponseNotification", response.clone());
        response
      }
    }
  }

  #[allow(non_snake_case)]
  pub fn loadCommands(&self, app: AppHandle) -> Response {
    match FileHelper::loadCommandsFromFile(&app) {
      Ok(commandsJson) => {
        let commands: Vec<Command> = from_str(&commandsJson).unwrap_or_else(|_| vec![]);
        self.setCommands(commands);
        let response = Response::new(
          Status::Success,
          "Commands loaded successfully.".to_string(),
          to_value(commandsJson).unwrap(),
        );
        let _ = app.emit("ResponseNotification", response.clone());
        response
      }
      Err(e) => {
        let response = Response::new(
          Status::Error,
          format!("Failed to load commands: {}", e),
          Value::Null,
        );
        let _ = app.emit("ResponseNotification", response.clone());
        response
      }
    }
  }

  #[allow(non_snake_case)]
  pub fn executeCommand(&self, voiceInput: &str) -> Option<String> {
    let commands = self.commands.lock().unwrap();
    for command in commands.iter() {
      for phrase in &command.triggerPhrases {
        if voiceInput.to_lowercase() == phrase.phrase.to_lowercase() {
          println!("Executing command: {}", command.name);
          return self.executeByType(command);
        }
      }
    }
    None
  }

  #[allow(non_snake_case)]
  pub fn getCommands(&self) -> std::sync::MutexGuard<'_, Vec<Command>> {
    self.commands.lock().unwrap()
  }

  #[allow(non_snake_case)]
  fn executeByType(&self, command: &Command) -> Option<String> {
    match command.commandType.as_str() {
      "open" => self.executeOpen(command),
      "close" => self.executeClose(command),
      "other" => self.executeOther(command),
      _ => Some(format!("Unknown command type: {}", command.commandType)),
    }
  }

  #[allow(non_snake_case)]
  fn executeOpen(&self, command: &Command) -> Option<String> {
    let output = match std::env::consts::OS {
      "windows" => OsCommand::new("cmd")
        .arg("/C")
        .arg("start")
        .arg("")
        .arg(&command.target)
        .spawn(),
      "linux" => OsCommand::new("sh").arg("-c").arg(&command.target).spawn(),
      "macos" => OsCommand::new("open").arg(&command.target).spawn(),
      "android" => OsCommand::new("sh").arg("-c").arg(&command.target).spawn(),
      "ios" => OsCommand::new("open").arg(&command.target).spawn(),
      _ => {
        return Some(format!("Unsupported platform: {}", std::env::consts::OS));
      }
    };

    match output {
      Ok(_) => Some(format!(
        "Successfully opened {}: {}",
        command.name, command.target
      )),
      Err(e) => Some(format!(
        "Error opening {}: {}. Details: {}",
        command.name, command.target, e
      )),
    }
  }

  #[allow(non_snake_case)]
  fn executeClose(&self, command: &Command) -> Option<String> {
    let output = match std::env::consts::OS {
      "windows" => OsCommand::new("taskkill")
        .arg("/IM")
        .arg(&command.target)
        .arg("/F")
        .spawn(),
      "linux" | "macos" => OsCommand::new("pkill")
        .arg("-f")
        .arg(&command.target)
        .spawn(),
      "android" => OsCommand::new("am")
        .arg("force-stop")
        .arg(&command.target)
        .spawn(),
      "ios" => {
        return Some("Close not implemented for iOS yet".to_string());
      }
      _ => {
        return Some(format!("Unsupported platform: {}", std::env::consts::OS));
      }
    };

    match output {
      Ok(_) => Some(format!(
        "Successfully closed {}: {}",
        command.name, command.target
      )),
      Err(e) => Some(format!(
        "Error closing {}: {}. Details: {}",
        command.name, command.target, e
      )),
    }
  }

  #[allow(non_snake_case)]
  fn executeOther(&self, command: &Command) -> Option<String> {
    let output = OsCommand::new("sh").arg("-c").arg(&command.target).spawn();

    match output {
      Ok(_) => Some(format!(
        "Successfully executed {}: {}",
        command.name, command.target
      )),
      Err(e) => Some(format!(
        "Error executing {}: {}. Details: {}",
        command.name, command.target, e
      )),
    }
  }
}
