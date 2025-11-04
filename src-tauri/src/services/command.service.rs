/* sys lib */
use serde_json::from_str;
use std::process::Command as OsCommand;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter};

/* helpers */
use crate::helpers::file::FileHelper;

/* models */
use crate::models::{
  command::{Command, TriggerPhrase},
  response::{Response, Status},
  voice_config::Language,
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
    let mut loadedCommands = match FileHelper::loadCommandsFromFile(&self.appHandle) {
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

    let programmaticCommands = self.getProgrammaticCommands();
    let mut hasNewProgrammaticCommands = false;

    for progCmd in &programmaticCommands {
      if !loadedCommands.iter().any(|c: &Command| c.id == progCmd.id) {
        loadedCommands.push(progCmd.clone());
        hasNewProgrammaticCommands = true;
      }
    }

    if hasNewProgrammaticCommands {
      if let Ok(jsonStr) = serde_json::to_string(&loadedCommands) {
        let _ = FileHelper::saveCommandsToFile(&self.appHandle, &jsonStr);
      }
    }

    *commandsLock = loadedCommands;
  }

  #[allow(non_snake_case)]
  pub fn setCommands(&self, newCommands: Vec<Command>) {
    let mut commands = self.commands.lock().unwrap();
    *commands = newCommands;
  }

  #[allow(non_snake_case)]
  pub fn saveCommands(&self, app: AppHandle, commands: Vec<Command>) -> Response<()> {
    let mut incomingCommands = commands;

    let programmaticCommands = self.getProgrammaticCommands();

    for progCmd in programmaticCommands {
      if !incomingCommands.iter().any(|c| c.id == progCmd.id) {
        incomingCommands.push(progCmd);
      }
    }

    let mergedCommandsStr = match serde_json::to_string(&incomingCommands) {
      Ok(jsonStr) => jsonStr,
      Err(e) => {
        let response = Response::new(
          Status::Error,
          format!("Failed to serialize commands to string: {}", e),
          (),
        );
        let _ = app.emit("ResponseNotification", response.clone());
        return response;
      }
    };

    match FileHelper::saveCommandsToFile(&app, &mergedCommandsStr) {
      Ok(_) => {
        self.reloadCommands();
        let response = Response::new(
          Status::Success,
          "Commands saved and reloaded successfully.".to_string(),
          (),
        );
        let _ = app.emit("ResponseNotification", response.clone());
        response
      }
      Err(e) => {
        let response = Response::new(Status::Error, format!("Failed to save commands: {}", e), ());
        let _ = app.emit("ResponseNotification", response.clone());
        return response;
      }
    }
  }

  #[allow(non_snake_case)]
  pub fn loadCommands(&self, app: AppHandle) -> Response<Vec<Command>> {
    match FileHelper::loadCommandsFromFile(&app) {
      Ok(commandsJson) => {
        let mut commands: Vec<Command> = match from_str(&commandsJson) {
          Ok(cmds) => cmds,
          Err(e) => {
            eprintln!(
              "Failed to parse commands JSON: {}, initializing with defaults",
              e
            );
            vec![]
          }
        };

        let programmaticCommands = self.getProgrammaticCommands();
        for progCmd in &programmaticCommands {
          if !commands.iter().any(|c| c.id == progCmd.id) {
            commands.push(progCmd.clone());
          }
        }

        if commands.len() > 0 && commands.iter().any(|c| c.isProgrammatic) {
          if let Ok(jsonStr) = serde_json::to_string(&commands) {
            let _ = FileHelper::saveCommandsToFile(&app, &jsonStr);
          }
        }

        self.setCommands(commands.clone());
        let response = Response::new(
          Status::Success,
          format!(
            "Commands loaded successfully. Found {} commands.",
            commands.len()
          ),
          commands,
        );
        let _ = app.emit("ResponseNotification", response.clone());
        response
      }
      Err(_e) => {
        let programmaticCommands = self.getProgrammaticCommands();
        if let Ok(jsonStr) = serde_json::to_string(&programmaticCommands) {
          let _ = FileHelper::saveCommandsToFile(&app, &jsonStr);
        }
        self.setCommands(programmaticCommands.clone());
        let response = Response::new(
          Status::Success,
          "Commands initialized with default programmable commands.".to_string(),
          programmaticCommands,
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

  #[allow(non_snake_case)]
  fn getProgrammaticCommands(&self) -> Vec<Command> {
    vec![
      Command {
        id: "programmatic-stop-listening".to_string(),
        name: "Stop Listening".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "stop listening".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "остановить прослушивание".to_string(),
          },
        ],
        target: "stop_listening".to_string(),
        commandType: "programmatic".to_string(),
        isProgrammatic: true,
      },
      Command {
        id: "programmatic-switch-chat".to_string(),
        name: "Switching to chat".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "switching to chat".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "переключиться в чат".to_string(),
          },
        ],
        target: "exit_chat".to_string(),
        commandType: "programmatic".to_string(),
        isProgrammatic: true,
      },
      Command {
        id: "programmatic-exit-chat".to_string(),
        name: "Exit from chat".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "exit from chat".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "выйти из чата".to_string(),
          },
        ],
        target: "exit_chat".to_string(),
        commandType: "programmatic".to_string(),
        isProgrammatic: true,
      },
      Command {
        id: "programmatic-stop-speech".to_string(),
        name: "Stop speech".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "stop speech".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "остановить речь".to_string(),
          },
        ],
        target: "stop_speech".to_string(),
        commandType: "programmatic".to_string(),
        isProgrammatic: true,
      },
      Command {
        id: "programmatic-stop-ai".to_string(),
        name: "Stop AI generation".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "stop think".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "остановить размышление".to_string(),
          },
        ],
        target: "stop_ai".to_string(),
        commandType: "programmatic".to_string(),
        isProgrammatic: true,
      },
    ]
  }
}
