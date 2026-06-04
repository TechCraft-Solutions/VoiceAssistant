use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tauri::AppHandle;
use tokio::sync::Mutex as TokioMutex;

use crate::helpers::debug_logger::Logger;
use crate::models::command::Command;
use crate::models::voice_config::VoiceConfig;
use crate::services::command::{CommandExecutionContext, CommandService};
use crate::services::search::SearchService;
use crate::services::tts::TtsService;

use super::VoiceState;

pub async fn process_command_mode(
  text: &str,
  config: &VoiceConfig,
  state: &mut VoiceState,
  appHandle: &AppHandle,
  ttsService: &Arc<TokioMutex<TtsService>>,
  commandService: &Arc<TokioMutex<CommandService>>,
  searchService: &Arc<TokioMutex<SearchService>>,
  listening: &Arc<AtomicBool>,
  logger: Logger,
) -> Result<(), String> {
  let loggerClone = logger.clone();

  let context = CommandExecutionContext {
    appHandle: appHandle.clone(),
    language: config.selectedLanguage.clone(),
    voiceInput: text.to_string(),
  };

  let (programmaticCommands, regularCommands) = commandService
    .lock()
    .await
    .findCommandsByPhrases(text, &context);

  for command in &programmaticCommands {
    super::programmatic_handler::execute_programmatic_command(
      command.clone(),
      state,
      appHandle,
      ttsService,
      commandService,
      listening,
      &context,
      &loggerClone,
    )
    .await?;
  }

  if !regularCommands.is_empty() {
    super::command_handler::execute_regular_commands(
      regularCommands.clone(),
      &context,
      commandService,
      ttsService,
      &loggerClone,
    )
    .await?;
  }

  if programmaticCommands.is_empty() && regularCommands.is_empty() {
    let textLower = text.to_lowercase();
    if textLower.starts_with("search ") || textLower.starts_with("find ") {
      let query = if textLower.starts_with("search ") {
        text[7..].trim()
      } else {
        text[5..].trim()
      };
      if !query.is_empty() {
        super::search_handler::process_search_mode(query, searchService, ttsService, &loggerClone)
          .await?;
      }
    }
  }

  Ok(())
}

pub async fn execute_regular_commands(
  commands: Vec<Command>,
  context: &CommandExecutionContext,
  commandService: &Arc<TokioMutex<CommandService>>,
  ttsService: &Arc<TokioMutex<TtsService>>,
  logger: &Logger,
) -> Result<(), String> {
  let results = commandService
    .lock()
    .await
    .executeMultipleCommands(&commands, context)
    .await;

  for (command, result) in commands.iter().zip(results.iter()) {
    logger.debug(&format!(
      "Executed command '{}': {}",
      command.name, result.message
    ));
  }

  ttsService
    .lock()
    .await
    .playAudioFile("audio/command_executed.wav")
    .await?;
  Ok(())
}
