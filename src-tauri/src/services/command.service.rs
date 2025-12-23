/* sys lib */
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{from_str, to_string};
use std::collections::HashMap;
use std::process::Command as OsCommand;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager};

/* helpers */
use crate::helpers::{common::CommonHelper, debug_logger::Logger, file::FileHelper};

/* models */
use crate::models::{
  command::{Command, TriggerPhrase},
  response::Status,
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
  fn canExecute(&self, command_type: &str) -> bool;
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
pub struct FileCommandRepository {
  appHandle: AppHandle,
}

#[async_trait]
impl CommandRepository for FileCommandRepository {
  #[allow(non_snake_case)]
  async fn loadCommands(&self) -> Result<Vec<Command>, String> {
    match FileHelper::loadCommandsFromFile(&self.appHandle) {
      Ok(jsonString) => {
        let mut commands: Vec<Command> =
          from_str(&jsonString).map_err(|e| format!("Failed to parse commands JSON: {}", e))?;

        let programmaticCommands = Self::getProgrammaticCommands();
        for progCmd in &programmaticCommands {
          if let Some(existing) = commands.iter_mut().find(|c| c.id == progCmd.id) {
            *existing = progCmd.clone();
          } else {
            commands.push(progCmd.clone());
          }
        }

        Ok(commands)
      }
      Err(_) => Ok(Self::getProgrammaticCommands()),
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

impl FileCommandRepository {
  #[allow(non_snake_case)]
  pub fn new(appHandle: AppHandle) -> Self {
    Self { appHandle }
  }

  #[allow(non_snake_case)]
  fn getProgrammaticCommands() -> Vec<Command> {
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
        enabled: true,
        isProgrammatic: true,
      },
      Command {
        id: "programmatic-stop".to_string(),
        name: "Stop (switch to standby)".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "stop".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "стоп".to_string(),
          },
        ],
        target: "switch_to_standby".to_string(),
        commandType: "programmatic".to_string(),
        enabled: true,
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
        enabled: true,
        isProgrammatic: true,
      },
      Command {
        id: "programmatic-switch-vlm-chat".to_string(),
        name: "Switching to VLM chat".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "switching to vision chat".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "переключиться в зрительный чат".to_string(),
          },
        ],
        target: "switch_vlm_chat".to_string(),
        commandType: "programmatic".to_string(),
        enabled: true,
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
        enabled: true,
        isProgrammatic: true,
      },
      Command {
        id: "programmatic-exit-vlm-chat".to_string(),
        name: "Exit from chat".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "exit from vision chat".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "выйти из зрительного чата".to_string(),
          },
        ],
        target: "exit_chat".to_string(),
        commandType: "programmatic".to_string(),
        enabled: true,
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
        enabled: true,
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
        enabled: true,
        isProgrammatic: true,
      },
      Command {
        id: "programmatic-switch-to-vlm-mode".to_string(),
        name: "Switch to Vision Mode".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "switching to vision mode".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "переключиться в режим зрения".to_string(),
          },
        ],
        target: "switch_to_vlm_mode".to_string(),
        commandType: "programmatic".to_string(),
        enabled: true,
        isProgrammatic: true,
      },
      Command {
        id: "programmatic-switch-to-normal-mode".to_string(),
        name: "Switch to Normal Mode".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "switching to simple mode".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "переключиться в простой режим".to_string(),
          },
        ],
        target: "switch_to_normal_mode".to_string(),
        commandType: "programmatic".to_string(),
        enabled: true,
        isProgrammatic: true,
      },
      Command {
        id: "programmatic-show-character".to_string(),
        name: "Show Character".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "show yourself".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "покажи себя".to_string(),
          },
        ],
        target: "show_character".to_string(),
        commandType: "programmatic".to_string(),
        enabled: true,
        isProgrammatic: true,
      },
      Command {
        id: "programmatic-hide-character".to_string(),
        name: "Hide Character".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "hide yourself".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "спрячься".to_string(),
          },
        ],
        target: "hide_character".to_string(),
        commandType: "programmatic".to_string(),
        enabled: true,
        isProgrammatic: true,
      },
      Command {
        id: "programmatic-character-happy".to_string(),
        name: "Character Happy Emotion".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "you make me happy".to_string(),
          },
          TriggerPhrase {
            language: Language::English,
            phrase: "show happiness".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "покажи радость".to_string(),
          },
        ],
        target: "emotion_happy".to_string(),
        commandType: "programmatic".to_string(),
        enabled: true,
        isProgrammatic: true,
      },
      Command {
        id: "programmatic-character-sad".to_string(),
        name: "Character Sad Emotion".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "show sadness".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "покажи грусть".to_string(),
          },
        ],
        target: "emotion_sad".to_string(),
        commandType: "programmatic".to_string(),
        enabled: true,
        isProgrammatic: true,
      },
      Command {
        id: "programmatic-character-surprised".to_string(),
        name: "Character Surprised Emotion".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "show surprise".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "покажи удивление".to_string(),
          },
        ],
        target: "emotion_surprised".to_string(),
        commandType: "programmatic".to_string(),
        enabled: true,
        isProgrammatic: true,
      },
      Command {
        id: "programmatic-character-thinking".to_string(),
        name: "Character Thinking Emotion".to_string(),
        triggerPhrases: vec![
          TriggerPhrase {
            language: Language::English,
            phrase: "show thinking".to_string(),
          },
          TriggerPhrase {
            language: Language::Russian,
            phrase: "покажи размышление".to_string(),
          },
        ],
        target: "emotion_thinking".to_string(),
        commandType: "programmatic".to_string(),
        enabled: true,
        isProgrammatic: true,
      },
    ]
  }
}

pub struct OpenCommandExecutor;

#[async_trait]
impl CommandExecutor for OpenCommandExecutor {
  #[allow(non_snake_case)]
  async fn execute(
    &self,
    command: &Command,
    _appHandle: &AppHandle,
  ) -> Result<CommandExecutionResult, String> {
    let startTime = std::time::Instant::now();

    let result = match std::env::consts::OS {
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
      _ => return Err(format!("Unsupported platform: {}", std::env::consts::OS)),
    };

    let executionTime = startTime.elapsed().as_millis() as u64;

    match result {
      Ok(_) => Ok(CommandExecutionResult {
        success: true,
        message: format!("Successfully opened {}: {}", command.name, command.target),
        commandId: command.id.clone(),
        executionTimeMs: executionTime,
      }),
      Err(e) => Ok(CommandExecutionResult {
        success: false,
        message: format!(
          "Error opening {}: {}. Details: {}",
          command.name, command.target, e
        ),
        commandId: command.id.clone(),
        executionTimeMs: executionTime,
      }),
    }
  }

  fn canExecute(&self, command_type: &str) -> bool {
    command_type == "open"
  }

  fn supportedPlatforms(&self) -> Vec<&'static str> {
    vec!["windows", "linux", "macos", "android", "ios"]
  }
}

pub struct CloseCommandExecutor;

#[async_trait]
impl CommandExecutor for CloseCommandExecutor {
  #[allow(non_snake_case)]
  async fn execute(
    &self,
    command: &Command,
    _appHandle: &AppHandle,
  ) -> Result<CommandExecutionResult, String> {
    let startTime = std::time::Instant::now();

    let result = match std::env::consts::OS {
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
      "ios" => return Err("Close not implemented for iOS yet".to_string()),
      _ => return Err(format!("Unsupported platform: {}", std::env::consts::OS)),
    };

    let executionTime = startTime.elapsed().as_millis() as u64;

    match result {
      Ok(_) => Ok(CommandExecutionResult {
        success: true,
        message: format!("Successfully closed {}: {}", command.name, command.target),
        commandId: command.id.clone(),
        executionTimeMs: executionTime,
      }),
      Err(e) => Ok(CommandExecutionResult {
        success: false,
        message: format!(
          "Error closing {}: {}. Details: {}",
          command.name, command.target, e
        ),
        commandId: command.id.clone(),
        executionTimeMs: executionTime,
      }),
    }
  }

  fn canExecute(&self, command_type: &str) -> bool {
    command_type == "close"
  }

  fn supportedPlatforms(&self) -> Vec<&'static str> {
    vec!["windows", "linux", "macos", "android"]
  }
}

pub struct OtherCommandExecutor;

#[async_trait]
impl CommandExecutor for OtherCommandExecutor {
  #[allow(non_snake_case)]
  async fn execute(
    &self,
    command: &Command,
    _appHandle: &AppHandle,
  ) -> Result<CommandExecutionResult, String> {
    let startTime = std::time::Instant::now();

    let result = match std::env::consts::OS {
      "windows" => OsCommand::new("cmd").arg("/C").arg(&command.target).spawn(),
      "linux" => OsCommand::new("sh").arg("-c").arg(&command.target).spawn(),
      "macos" => OsCommand::new("sh").arg("-c").arg(&command.target).spawn(),
      "android" => OsCommand::new("sh").arg("-c").arg(&command.target).spawn(),
      "ios" => OsCommand::new("sh").arg("-c").arg(&command.target).spawn(),
      _ => return Err(format!("Unsupported platform: {}", std::env::consts::OS)),
    };

    let executionTime = startTime.elapsed().as_millis() as u64;

    match result {
      Ok(_) => Ok(CommandExecutionResult {
        success: true,
        message: format!("Successfully executed {}: {}", command.name, command.target),
        commandId: command.id.clone(),
        executionTimeMs: executionTime,
      }),
      Err(e) => Ok(CommandExecutionResult {
        success: false,
        message: format!(
          "Error executing {}: {}. Details: {}",
          command.name, command.target, e
        ),
        commandId: command.id.clone(),
        executionTimeMs: executionTime,
      }),
    }
  }

  fn canExecute(&self, command_type: &str) -> bool {
    command_type == "other"
  }

  fn supportedPlatforms(&self) -> Vec<&'static str> {
    vec!["linux", "macos", "windows", "android", "ios"]
  }
}

pub struct ProgrammaticCommandExecutor;

#[async_trait]
impl CommandExecutor for ProgrammaticCommandExecutor {
  #[allow(non_snake_case)]
  async fn execute(
    &self,
    command: &Command,
    appHandle: &AppHandle,
  ) -> Result<CommandExecutionResult, String> {
    let startTime = std::time::Instant::now();

    let result = match command.target.as_str() {
      "stop_listening"
      | "exit_chat"
      | "stop_speech"
      | "stop_ai"
      | "switch_to_vlm_mode"
      | "switch_to_normal_mode"
      | "switch_to_standby" => Ok(()),
      "emotion_happy" => {
        let state = appHandle.state::<crate::AppState>();
        let service = state.characterWindowService.lock().await;
        let result = service.setCharacterEmotion("happy".to_string()).await;
        if result.status != Status::Success {
          eprintln!("Error setting happy emotion: {}", result.message);
        }
        Ok(())
      }
      "emotion_sad" => {
        let state = appHandle.state::<crate::AppState>();
        let service = state.characterWindowService.lock().await;
        let result = service.setCharacterEmotion("sad".to_string()).await;
        if result.status != Status::Success {
          eprintln!("Error setting sad emotion: {}", result.message);
        }
        Ok(())
      }
      "emotion_surprised" => {
        let state = appHandle.state::<crate::AppState>();
        let service = state.characterWindowService.lock().await;
        let result = service.setCharacterEmotion("surprised".to_string()).await;
        if result.status != Status::Success {
          eprintln!("Error setting surprised emotion: {}", result.message);
        }
        Ok(())
      }
      "emotion_thinking" => {
        let state = appHandle.state::<crate::AppState>();
        let service = state.characterWindowService.lock().await;
        let result = service.setCharacterEmotion("thinking".to_string()).await;
        if result.status != Status::Success {
          eprintln!("Error setting thinking emotion: {}", result.message);
        }
        Ok(())
      }
      _ => Err(format!("Unknown programmatic command: {}", command.target)),
    };

    let executionTime = startTime.elapsed().as_millis() as u64;

    match result {
      Ok(_) => Ok(CommandExecutionResult {
        success: true,
        message: format!("Programmatic command executed: {}", command.name),
        commandId: command.id.clone(),
        executionTimeMs: executionTime,
      }),
      Err(e) => Ok(CommandExecutionResult {
        success: false,
        message: format!("Programmatic command failed: {}", e),
        commandId: command.id.clone(),
        executionTimeMs: executionTime,
      }),
    }
  }

  fn canExecute(&self, command_type: &str) -> bool {
    command_type == "programmatic"
  }

  fn supportedPlatforms(&self) -> Vec<&'static str> {
    vec!["windows", "linux", "macos", "android", "ios"]
  }
}

pub struct CommandValidatorImpl;

#[async_trait]
impl CommandValidator for CommandValidatorImpl {
  async fn validateCommand(&self, command: &Command) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();

    if command.name.trim().is_empty() {
      errors.push("Command name cannot be empty".to_string());
    }

    if command.triggerPhrases.is_empty() {
      errors.push("Command must have at least one trigger phrase".to_string());
    }

    if command.target.trim().is_empty() {
      errors.push("Command target cannot be empty".to_string());
    }

    if command.commandType.trim().is_empty() {
      errors.push("Command type cannot be empty".to_string());
    }

    for phrase in &command.triggerPhrases {
      if let Err(phrase_errors) = self.validateTriggerPhrase(phrase).await {
        errors.push(format!(
          "Trigger phrase validation failed: {}",
          phrase_errors
        ));
      }
    }

    if errors.is_empty() {
      Ok(())
    } else {
      Err(errors)
    }
  }

  async fn validateTriggerPhrase(&self, phrase: &TriggerPhrase) -> Result<(), String> {
    if phrase.phrase.trim().is_empty() {
      return Err("Trigger phrase cannot be empty".to_string());
    }

    if phrase.phrase.len() < 2 {
      return Err("Trigger phrase must be at least 2 characters long".to_string());
    }

    Ok(())
  }
}

impl CommandService {
  #[allow(non_snake_case)]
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

    Self {
      repository,
      executors,
      validator,
      commandsCache: Mutex::new(Vec::new()),
      appHandle,
      logger,
    }
  }

  #[allow(non_snake_case)]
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

  #[allow(non_snake_case)]
  pub async fn executeCommand(
    &self,
    voiceInput: &str,
    context: CommandExecutionContext,
  ) -> Option<CommandExecutionResult> {
    self.logger.debug(&format!(
      "Command Service: Attempting to execute command from voice input of {} characters",
      voiceInput.len()
    ));

    let commands = self.commandsCache.lock().unwrap().clone();

    for mut command in commands {
      if !command.enabled {
        continue;
      }
      for phrase in &command.triggerPhrases {
        let voiceLower = voiceInput.to_lowercase();
        let phraseLower = &phrase.phrase.to_lowercase();
        let mut isMatch = false;
        let mut messageValue = String::new();

        if let Some(placeholderPos) = phrase.phrase.find("${message}") {
          let prefix = &phrase.phrase[..placeholderPos];
          let prefixLower = prefix.to_lowercase();

          if voiceLower.starts_with(&prefixLower)
            && voiceLower.len() > prefixLower.len()
            && phrase.language == context.language
          {
            messageValue = voiceLower[prefixLower.len()..].to_string();
            isMatch = true;
          }
        } else if voiceLower == *phraseLower && phrase.language == context.language {
          isMatch = true;
        }

        if isMatch {
          self.logger.debug(&format!(
            "Command Service: Found matching command '{}' for phrase '{}'",
            command.name, phrase.phrase
          ));

          if !messageValue.is_empty() {
            command.target = command.target.replace("${message}", &messageValue);
            self.logger.debug(&format!(
              "Command Service: Replaced ${} in target, new target: {}",
              "message", command.target
            ));
          }

          if let Some(executor) = self.executors.get(&command.commandType) {
            match executor.execute(&command, &context.appHandle).await {
              Ok(result) => {
                self.logger.success(&format!(
                  "Command Service: Successfully executed command '{}', success: {}",
                  command.name, result.success
                ));

                return Some(result);
              }
              Err(e) => {
                self.logger.error(&format!(
                  "Command Service: Failed to execute command '{}': {}",
                  command.name, e
                ));

                println!("Command execution error: {}", e);
                CommonHelper::emitUserError(&context.appHandle, "Failed to execute the command. Please check the command configuration and try again.");
                let _ = context.appHandle.emit(
                  "CommandExecutionError",
                  serde_json::json!({
                    "commandId": command.id,
                    "error": e
                  }),
                );

                return Some(CommandExecutionResult {
                  success: false,
                  message: "Command execution failed".to_string(),
                  commandId: command.id,
                  executionTimeMs: 0,
                });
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

            return Some(CommandExecutionResult {
              success: false,
              message: "No executor found".to_string(),
              commandId: command.id,
              executionTimeMs: 0,
            });
          }
        }
      }
    }

    self
      .logger
      .debug("Command Service: No matching command found for voice input");

    None
  }

  #[allow(non_snake_case)]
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

  #[allow(non_snake_case)]
  pub async fn updateCommand(&self, updated_command: Command) -> Result<(), Vec<String>> {
    self.logger.debug(&format!(
      "Command Service: Updating command '{}' with ID {}",
      updated_command.name, updated_command.id
    ));
    self.validator.validateCommand(&updated_command).await?;

    let mut commands = self.commandsCache.lock().unwrap().clone();

    if let Some(index) = commands.iter().position(|c| c.id == updated_command.id) {
      if commands[index].isProgrammatic {
        self.logger.warn(&format!(
          "Command Service: Attempted to update programmatic command '{}' with ID {}",
          updated_command.name, updated_command.id
        ));
        return Err(vec!["Cannot modify programmatic commands".to_string()]);
      }

      commands[index] = updated_command.clone();
      if let Err(e) = self.repository.saveCommands(&commands).await {
        self.logger.error(&format!(
          "Command Service: Failed to save commands after updating '{}': {}",
          updated_command.name, e
        ));
        return Err(vec![e]);
      }
      *self.commandsCache.lock().unwrap() = commands;

      self.logger.success(&format!(
        "Command Service: Successfully updated command '{}' with ID {}",
        updated_command.name, updated_command.id
      ));

      let _ = self.appHandle.emit(
        "CommandUpdated",
        serde_json::json!({
          "commandId": updated_command.id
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

  #[allow(non_snake_case)]
  pub async fn deleteCommand(&self, commandId: &str) -> Result<(), String> {
    self.logger.debug(&format!(
      "Command Service: Deleting command with ID {}",
      commandId
    ));
    let mut commands = self.commandsCache.lock().unwrap().clone();

    if let Some(index) = commands.iter().position(|c| c.id == commandId) {
      let command_name = commands[index].name.clone();
      if commands[index].isProgrammatic {
        self.logger.warn(&format!(
          "Command Service: Attempted to delete programmatic command '{}' with ID {}",
          command_name, commandId
        ));
        return Err("Cannot delete programmatic commands".to_string());
      }

      commands.remove(index);
      if let Err(e) = self.repository.saveCommands(&commands).await {
        self.logger.error(&format!(
          "Command Service: Failed to save commands after deleting '{}': {}",
          command_name, e
        ));
        return Err(e);
      }
      *self.commandsCache.lock().unwrap() = commands;

      self.logger.success(&format!(
        "Command Service: Successfully deleted command '{}' with ID {}",
        command_name, commandId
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

  #[allow(non_snake_case)]
  pub fn getCommands(&self) -> Vec<Command> {
    let commands = self.commandsCache.lock().unwrap().clone();
    self.logger.debug(&format!(
      "Command Service: Retrieved {} commands from cache",
      commands.len()
    ));
    commands
  }

  #[allow(non_snake_case)]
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

  #[allow(non_snake_case)]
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

  #[allow(non_snake_case)]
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

  #[allow(non_snake_case)]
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
