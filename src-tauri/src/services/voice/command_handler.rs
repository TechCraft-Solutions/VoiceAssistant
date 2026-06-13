use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tauri::AppHandle;
use tokio::sync::Mutex as TokioMutex;

use crate::helpers::debug_logger::Logger;
use crate::models::command::Command;
use crate::models::response::{Response, Status};
use crate::models::voice_config::VoiceConfig;
use crate::services::command::{CommandExecutionContext, CommandService};
use crate::services::search::SearchService;
use crate::services::tts::TtsService;
use crate::services::voice_common::VoiceModeState;

use super::ProgrammaticCommands;

use super::VoiceState;

pub async fn process_command_mode(
  text: &str,
  config: &VoiceConfig,
  state: &mut VoiceState,
  app_handle: &AppHandle,
  tts_service: &Arc<TokioMutex<TtsService>>,
  command_service: &Arc<TokioMutex<CommandService>>,
  search_service: &Arc<TokioMutex<SearchService>>,
  listening: &Arc<AtomicBool>,
  logger: Logger,
) -> Result<(), String> {
  let logger_clone = logger.clone();

  let context = CommandExecutionContext {
    app_handle: app_handle.clone(),
    language: config.selected_language.clone(),
    voice_input: text.to_string(),
  };

  let (programmatic_commands, regular_commands) = command_service
    .lock()
    .await
    .find_commands_by_phrases(text, &context);

  let mut voice_state: VoiceModeState = match state {
    VoiceState::Standby => VoiceModeState::Standby,
    VoiceState::WaitingCommand(_) => VoiceModeState::WaitingCommand,
    VoiceState::Chat => VoiceModeState::Chat,
  };

  for command in &programmatic_commands {
    ProgrammaticCommands::execute_voice_command(
      command,
      &mut voice_state,
      app_handle,
      tts_service,
      command_service,
      listening,
      &context,
      &logger_clone,
    )
    .await?;
  }

  *state = match voice_state {
    VoiceModeState::Standby => VoiceState::Standby,
    VoiceModeState::WaitingCommand => VoiceState::WaitingCommand(tokio::time::Instant::now()),
    VoiceModeState::Chat => VoiceState::Chat,
  };

  if !regular_commands.is_empty() {
    super::command_handler::execute_regular_commands(
      regular_commands.clone(),
      &context,
      command_service,
      tts_service,
      &logger_clone,
    )
    .await?;
  }

  if programmatic_commands.is_empty() && regular_commands.is_empty() {
    let text_lower = text.to_lowercase();
    if text_lower.starts_with("search ") || text_lower.starts_with("find ") {
      let query = if text_lower.starts_with("search ") {
        text[7..].trim()
      } else {
        text[5..].trim()
      };
      if !query.is_empty() {
        let search = search_service.lock().await;
        match search.search(query).await {
          Response {
            status: Status::Success,
            data,
            ..
          } => {
            if let Some(answer) = data.as_str() {
              logger_clone.debug(&format!("Search result: {}", answer));
              let mut tts = tts_service.lock().await;
              let _ = tts.speak(answer, "text").await;
            }
          }
          Response { message, .. } => {
            logger_clone.error(&format!("Search failed: {}", message));
          }
        }
      }
    }
  }

  Ok(())
}

pub async fn execute_regular_commands(
  commands: Vec<Command>,
  context: &CommandExecutionContext,
  command_service: &Arc<TokioMutex<CommandService>>,
  tts_service: &Arc<TokioMutex<TtsService>>,
  logger: &Logger,
) -> Result<(), String> {
  let results = command_service
    .lock()
    .await
    .execute_multiple_commands(&commands, context)
    .await;

  for (command, result) in commands.iter().zip(results.iter()) {
    logger.debug(&format!(
      "Executed command '{}': {}",
      command.name, result.message
    ));
  }

  tts_service
    .lock()
    .await
    .play_audio_file("audio/command_executed.wav")
    .await?;
  Ok(())
}
