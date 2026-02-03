/* sys lib */
use async_trait::async_trait;
use regex::Regex;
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

/* services */
use crate::services::music::MusicSearchQuery;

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

#[allow(non_snake_case)]
impl FileCommandRepository {
  pub fn new(appHandle: AppHandle) -> Self {
    Self { appHandle }
  }

  fn createProgrammaticCommand(
    id: &str,
    name: &str,
    englishPhrase: &str,
    russianPhrase: &str,
    target: &str,
  ) -> Command {
    Command {
      id: id.to_string(),
      name: name.to_string(),
      triggerPhrases: vec![
        TriggerPhrase {
          language: Language::English,
          phrase: englishPhrase.to_string(),
        },
        TriggerPhrase {
          language: Language::Russian,
          phrase: russianPhrase.to_string(),
        },
      ],
      target: target.to_string(),
      commandType: "programmatic".to_string(),
      enabled: true,
      isProgrammatic: true,
    }
  }

  fn createEmotionCommand(
    id: &str,
    name: &str,
    englishPhrases: Vec<&str>,
    russianPhrase: &str,
    target: &str,
  ) -> Command {
    let mut triggerPhrases = englishPhrases
      .into_iter()
      .map(|phrase| TriggerPhrase {
        language: Language::English,
        phrase: phrase.to_string(),
      })
      .collect::<Vec<_>>();

    triggerPhrases.push(TriggerPhrase {
      language: Language::Russian,
      phrase: russianPhrase.to_string(),
    });

    Command {
      id: id.to_string(),
      name: name.to_string(),
      triggerPhrases,
      target: target.to_string(),
      commandType: "programmatic".to_string(),
      enabled: true,
      isProgrammatic: true,
    }
  }

  fn getProgrammaticCommands() -> Vec<Command> {
    vec![
      Self::createProgrammaticCommand(
        "programmatic-stop-listening",
        "Stop Listening",
        "stop listening",
        "остановить прослушивание",
        "stop_listening",
      ),
      Self::createProgrammaticCommand(
        "programmatic-stop",
        "Stop (stop speech and AI)",
        "stop",
        "стоп",
        "stop_all",
      ),
      Self::createProgrammaticCommand(
        "programmatic-switch-chat",
        "Switching to chat",
        "switching to chat",
        "переключиться в чат",
        "exit_chat",
      ),
      Self::createProgrammaticCommand(
        "programmatic-switch-vlm-chat",
        "Switching to VLM chat",
        "switching to vision chat",
        "переключиться в зрительный чат",
        "switch_vlm_chat",
      ),
      Self::createProgrammaticCommand(
        "programmatic-exit-chat",
        "Exit from chat",
        "exit from chat",
        "выйти из чата",
        "exit_chat",
      ),
      Self::createProgrammaticCommand(
        "programmatic-exit-vlm-chat",
        "Exit from chat",
        "exit from vision chat",
        "выйти из зрительного чата",
        "exit_chat",
      ),
      Self::createProgrammaticCommand(
        "programmatic-switch-to-vlm-mode",
        "Switch to Vision Mode",
        "switching to vision mode",
        "переключиться в режим зрения",
        "switch_to_vlm_mode",
      ),
      Self::createProgrammaticCommand(
        "programmatic-switch-to-normal-mode",
        "Switch to Normal Mode",
        "switching to simple mode",
        "переключиться в простой режим",
        "switch_to_normal_mode",
      ),
      Self::createProgrammaticCommand(
        "programmatic-show-character",
        "Show Character",
        "show yourself",
        "покажи себя",
        "show_character",
      ),
      Self::createProgrammaticCommand(
        "programmatic-hide-character",
        "Hide Character",
        "hide yourself",
        "спрячься",
        "hide_character",
      ),
      Self::createEmotionCommand(
        "programmatic-character-happy",
        "Character Happy Emotion",
        vec!["you make me happy", "show happiness"],
        "покажи радость",
        "emotion_happy",
      ),
      Self::createEmotionCommand(
        "programmatic-character-sad",
        "Character Sad Emotion",
        vec!["show sadness"],
        "покажи грусть",
        "emotion_sad",
      ),
      Self::createEmotionCommand(
        "programmatic-character-surprised",
        "Character Surprised Emotion",
        vec!["show surprise"],
        "покажи удивление",
        "emotion_surprised",
      ),
      Self::createEmotionCommand(
        "programmatic-character-thinking",
        "Character Thinking Emotion",
        vec!["show thinking"],
        "покажи размышление",
        "emotion_thinking",
      ),
      Self::createMusicCommand(
        "programmatic-music-play",
        "Play Music",
        "play ${message}",
        "включи ${message}",
        "music_play|${message}",
      ),
    ]
  }

  fn createMusicCommand(
    id: &str,
    name: &str,
    englishPhrase: &str,
    russianPhrase: &str,
    target: &str,
  ) -> Command {
    Command {
      id: id.to_string(),
      name: name.to_string(),
      triggerPhrases: vec![
        TriggerPhrase {
          language: Language::English,
          phrase: englishPhrase.to_string(),
        },
        TriggerPhrase {
          language: Language::Russian,
          phrase: russianPhrase.to_string(),
        },
      ],
      target: target.to_string(),
      commandType: "music".to_string(),
      enabled: true,
      isProgrammatic: true,
    }
  }
}

pub struct OpenCommandExecutor;

#[async_trait]
#[allow(non_snake_case)]
impl CommandExecutor for OpenCommandExecutor {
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

  fn canExecute(&self, commandType: &str) -> bool {
    commandType == "open"
  }

  fn supportedPlatforms(&self) -> Vec<&'static str> {
    vec!["windows", "linux", "macos", "android", "ios"]
  }
}

pub struct CloseCommandExecutor;

#[async_trait]
#[allow(non_snake_case)]
impl CommandExecutor for CloseCommandExecutor {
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

  fn canExecute(&self, commandType: &str) -> bool {
    commandType == "close"
  }

  fn supportedPlatforms(&self) -> Vec<&'static str> {
    vec!["windows", "linux", "macos", "android"]
  }
}

pub struct OtherCommandExecutor;

#[async_trait]
#[allow(non_snake_case)]
impl CommandExecutor for OtherCommandExecutor {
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

  fn canExecute(&self, commandType: &str) -> bool {
    commandType == "other"
  }

  fn supportedPlatforms(&self) -> Vec<&'static str> {
    vec!["linux", "macos", "windows", "android", "ios"]
  }
}

pub struct ProgrammaticCommandExecutor;

pub struct MusicCommandExecutor;

#[async_trait]
#[allow(non_snake_case)]
impl CommandExecutor for ProgrammaticCommandExecutor {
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

  fn canExecute(&self, commandType: &str) -> bool {
    commandType == "programmatic"
  }

  fn supportedPlatforms(&self) -> Vec<&'static str> {
    vec!["windows", "linux", "macos", "android", "ios"]
  }
}

#[async_trait]
#[allow(non_snake_case)]
impl CommandExecutor for MusicCommandExecutor {
  async fn execute(
    &self,
    command: &Command,
    appHandle: &AppHandle,
  ) -> Result<CommandExecutionResult, String> {
    let startTime = std::time::Instant::now();

    let state = appHandle.state::<crate::AppState>();
    let musicService = state.musicService.lock().await;
    let searchService = state.searchService.lock().await;

    let result = if command.target.starts_with("music_play|") {
      let query = &command.target[11..];
      let _language = if command
        .triggerPhrases
        .iter()
        .any(|p| p.language == Language::Russian)
      {
        Language::Russian
      } else {
        Language::English
      };

      if let Some(app) = musicService.getPreferredApp() {
        let mut musicQuery = MusicSearchQuery {
          query: query.to_string(),
          songTitle: Some(query.to_string()),
          artist: None,
          album: None,
        };

        // If YouTube Music, try to find a direct play link
        if matches!(app.app, crate::services::music::MusicApp::YouTubeMusic) {
          if let Some(direct_link) = searchService.findYoutubeLink(query).await {
            musicQuery.query = direct_link;
          }
        }
        musicService.playMusic(&musicQuery, &app)
      } else {
        Err("No music application installed".to_string())
      }
    } else {
      Err(format!("Unknown music command: {}", command.target))
    };

    let executionTime = startTime.elapsed().as_millis() as u64;

    match result {
      Ok(_) => Ok(CommandExecutionResult {
        success: true,
        message: format!("Music command executed: {}", command.name),
        commandId: command.id.clone(),
        executionTimeMs: executionTime,
      }),
      Err(e) => Ok(CommandExecutionResult {
        success: false,
        message: format!("Music command failed: {}", e),
        commandId: command.id.clone(),
        executionTimeMs: executionTime,
      }),
    }
  }

  fn canExecute(&self, commandType: &str) -> bool {
    commandType == "music"
  }

  fn supportedPlatforms(&self) -> Vec<&'static str> {
    vec!["windows", "linux", "macos"]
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
      if let Err(phraseErrors) = self.validateTriggerPhrase(phrase).await {
        errors.push(format!(
          "Trigger phrase validation failed: {}",
          phraseErrors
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

#[allow(non_snake_case)]
impl CommandService {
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
    executors.insert(
      "music".to_string(),
      Arc::new(MusicCommandExecutor) as Arc<dyn CommandExecutor>,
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

  async fn executeCommandInternal(
    &self,
    command: &Command,
    context: &CommandExecutionContext,
    logPrefix: &str,
  ) -> Option<CommandExecutionResult> {
    if let Some(executor) = self.executors.get(&command.commandType) {
      match executor.execute(command, &context.appHandle).await {
        Ok(result) => {
          self.logger.success(&format!(
            "Command Service: Successfully executed {}'{}', success: {}",
            logPrefix, command.name, result.success
          ));
          Some(result)
        }
        Err(e) => {
          self.logger.error(&format!(
            "Command Service: Failed to execute {}'{}': {}",
            logPrefix, command.name, e
          ));
          println!("Command execution error: {}", e);
          CommonHelper::emitUserError(
            &context.appHandle,
            "Failed to execute the command. Please check the command configuration and try again.",
          );
          let _ = context.appHandle.emit(
            "CommandExecutionError",
            serde_json::json!({
              "commandId": command.id,
              "error": e
            }),
          );
          Some(CommandExecutionResult {
            success: false,
            message: "Command execution failed".to_string(),
            commandId: command.id.clone(),
            executionTimeMs: 0,
          })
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
      Some(CommandExecutionResult {
        success: false,
        message: "No executor found".to_string(),
        commandId: command.id.clone(),
        executionTimeMs: 0,
      })
    }
  }

  pub async fn executeSpecificCommand(
    &self,
    command: &Command,
    context: CommandExecutionContext,
  ) -> Option<CommandExecutionResult> {
    self
      .executeCommandInternal(command, &context, "specific command ")
      .await
  }

  pub async fn executeMultipleCommands(
    &self,
    commands: &[Command],
    context: &CommandExecutionContext,
  ) -> Vec<CommandExecutionResult> {
    let mut results = Vec::with_capacity(commands.len());

    for command in commands {
      if let Some(result) = self
        .executeCommandInternal(command, context, "command ")
        .await
      {
        results.push(result);
      }
    }

    results
  }

  pub fn findCommandsByPhrases(
    &self,
    voiceInput: &str,
    context: &CommandExecutionContext,
  ) -> (Vec<Command>, Vec<Command>) {
    let commands = self.commandsCache.lock().unwrap();
    let mut programmaticCommands = Vec::new();
    let mut regularCommands = Vec::new();
    let voiceLower = voiceInput.to_lowercase();

    for command in commands.iter() {
      if !command.enabled {
        continue;
      }

      for phrase in &command.triggerPhrases {
        if phrase.language == context.language
          && self.matchesPhraseOptimized(&phrase.phrase, &voiceLower)
        {
          let mut commandClone = command.clone();
          self.applyMessageReplacementOptimized(&mut commandClone, phrase, &voiceLower);

          if command.isProgrammatic {
            programmaticCommands.push(commandClone);
          } else {
            regularCommands.push(commandClone);
          }
          break;
        }
      }
    }

    (programmaticCommands, regularCommands)
  }

  fn matchesPhraseOptimized(&self, phrase: &str, voiceLower: &str) -> bool {
    if voiceLower.is_empty() || phrase.is_empty() {
      return false;
    }

    if let Some(placeholderPos) = phrase.find("${message}") {
      let prefix = &phrase[..placeholderPos];
      if prefix.is_empty() {
        return voiceLower.len() > placeholderPos;
      }

      let prefixLower = prefix.to_lowercase();
      voiceLower.starts_with(&prefixLower) && voiceLower.len() > prefixLower.len()
    } else {
      let pattern = format!(r"\b{}\b", regex::escape(&phrase.to_lowercase()));
      if let Ok(re) = Regex::new(&pattern) {
        re.is_match(voiceLower)
      } else {
        false
      }
    }
  }

  fn applyMessageReplacementOptimized(
    &self,
    command: &mut Command,
    phrase: &TriggerPhrase,
    voiceLower: &str,
  ) {
    if let Some(placeholderPos) = phrase.phrase.find("${message}") {
      let prefix = &phrase.phrase[..placeholderPos];
      let prefixLower = prefix.to_lowercase();

      if voiceLower.starts_with(&prefixLower) && voiceLower.len() > prefixLower.len() {
        let messageValue = voiceLower[prefixLower.len()..].to_string();
        command.target = command.target.replace("${message}", &messageValue);
      }
    }
  }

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

  pub async fn updateCommand(&self, updatedCommand: Command) -> Result<(), Vec<String>> {
    self.logger.debug(&format!(
      "Command Service: Updating command '{}' with ID {}",
      updatedCommand.name, updatedCommand.id
    ));
    self.validator.validateCommand(&updatedCommand).await?;

    let mut commands = self.commandsCache.lock().unwrap().clone();

    if let Some(index) = commands.iter().position(|c| c.id == updatedCommand.id) {
      if commands[index].isProgrammatic {
        self.logger.warn(&format!(
          "Command Service: Attempted to update programmatic command '{}' with ID {}",
          updatedCommand.name, updatedCommand.id
        ));
        return Err(vec!["Cannot modify programmatic commands".to_string()]);
      }

      commands[index] = updatedCommand.clone();
      if let Err(e) = self.repository.saveCommands(&commands).await {
        self.logger.error(&format!(
          "Command Service: Failed to save commands after updating '{}': {}",
          updatedCommand.name, e
        ));
        return Err(vec![e]);
      }
      *self.commandsCache.lock().unwrap() = commands;

      self.logger.success(&format!(
        "Command Service: Successfully updated command '{}' with ID {}",
        updatedCommand.name, updatedCommand.id
      ));

      let _ = self.appHandle.emit(
        "CommandUpdated",
        serde_json::json!({
          "commandId": updatedCommand.id
        }),
      );

      Ok(())
    } else {
      self.logger.error(&format!(
        "Command Service: Command not found for update with ID {}",
        updatedCommand.id
      ));
      Err(vec!["Command not found".to_string()])
    }
  }

  pub async fn deleteCommand(&self, commandId: &str) -> Result<(), String> {
    self.logger.debug(&format!(
      "Command Service: Deleting command with ID {}",
      commandId
    ));
    let mut commands = self.commandsCache.lock().unwrap().clone();

    if let Some(index) = commands.iter().position(|c| c.id == commandId) {
      let commandName = commands[index].name.clone();
      if commands[index].isProgrammatic {
        self.logger.warn(&format!(
          "Command Service: Attempted to delete programmatic command '{}' with ID {}",
          commandName, commandId
        ));
        return Err("Cannot delete programmatic commands".to_string());
      }

      commands.remove(index);
      if let Err(e) = self.repository.saveCommands(&commands).await {
        self.logger.error(&format!(
          "Command Service: Failed to save commands after deleting '{}': {}",
          commandName, e
        ));
        return Err(e);
      }
      *self.commandsCache.lock().unwrap() = commands;

      self.logger.success(&format!(
        "Command Service: Successfully deleted command '{}' with ID {}",
        commandName, commandId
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

  pub fn getCommands(&self) -> Vec<Command> {
    let commands = self.commandsCache.lock().unwrap().clone();
    self.logger.debug(&format!(
      "Command Service: Retrieved {} commands from cache",
      commands.len()
    ));
    commands
  }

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
