use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex as TokioMutex;

use crate::helpers::debug_logger::Logger;
use crate::models::command::Command;
use crate::services::command::{CommandExecutionContext, CommandService};
use crate::services::tts::TtsService;
use crate::services::voice_common::VoiceModeState;

pub struct ProgrammaticCommands;

impl ProgrammaticCommands {
  pub async fn execute_voice_command(
    command: &Command,
    state: &mut VoiceModeState,
    app_handle: &AppHandle,
    tts_service: &Arc<TokioMutex<TtsService>>,
    command_service: &Arc<TokioMutex<CommandService>>,
    listening: &Arc<AtomicBool>,
    context: &CommandExecutionContext,
    logger: &Logger,
  ) -> Result<bool, String> {
    match command.id.as_str() {
      "programmatic-stop-listening" => {
        *state = VoiceModeState::Standby;
        listening.store(false, Ordering::SeqCst);
        let _ = app_handle.emit(
          "VoskStateChanged",
          serde_json::json!({"isListening": false}),
        );
        tts_service
          .lock()
          .await
          .play_audio_file("audio/stop_listening.wav")
          .await?;
        logger.debug("Voice listening stopped via programmatic command");
        return Ok(true);
      }
      "programmatic-switch-chat" => {
        *state = VoiceModeState::Chat;
        tts_service
          .lock()
          .await
          .play_audio_file("audio/switching_chat.wav")
          .await?;
        logger.debug("Switched to chat mode via programmatic command");
        return Ok(true);
      }
      "programmatic-exit-chat" => {
        if matches!(state, VoiceModeState::Chat) {
          *state = VoiceModeState::WaitingCommand;
          tts_service
            .lock()
            .await
            .play_audio_file("audio/exit_chat.wav")
            .await?;
          logger.debug("Exited chat mode via programmatic command");
        }
        return Ok(true);
      }
      "programmatic-exit-waiting" => {
        if matches!(state, VoiceModeState::WaitingCommand) {
          *state = VoiceModeState::Standby;
          tts_service
            .lock()
            .await
            .play_audio_file("audio/exit_chat.wav")
            .await?;
          logger.debug("Exited waiting mode via programmatic command");
        }
        return Ok(true);
      }
      "programmatic-stop" => {
        *state = VoiceModeState::Standby;
        tts_service.lock().await.stop_speech().await;
        tts_service
          .lock()
          .await
          .play_audio_file("audio/roger_that.wav")
          .await?;
        logger.debug("Voice service stopped via programmatic command");
        return Ok(true);
      }
      _ => {
        let cmd_context = CommandExecutionContext {
          app_handle: context.app_handle.clone(),
          language: context.language.clone(),
          voice_input: context.voice_input.clone(),
        };
        if let Some(result) = command_service
          .lock()
          .await
          .execute_specific_command(command, cmd_context)
          .await
        {
          logger.debug(&format!(
            "Programmatic command executed: {}",
            result.message
          ));
          return Ok(true);
        }
      }
    }
    Ok(false)
  }
}
