use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex as TokioMutex;
use tokio::time::Instant;

use crate::helpers::debug_logger::Logger;
use crate::models::command::Command;
use crate::services::command::{CommandExecutionContext, CommandService};
use crate::services::tts::TtsService;

use super::VoiceEnabled;
use super::VoiceState;

pub async fn execute_programmatic_command(
  command: Command,
  state: &mut VoiceState,
  app_handle: &AppHandle,
  tts_service: &Arc<TokioMutex<TtsService>>,
  command_service: &Arc<TokioMutex<CommandService>>,
  listening: &Arc<AtomicBool>,
  context: &CommandExecutionContext,
  logger: &Logger,
) -> Result<(), String> {
  match command.id.as_str() {
    "programmatic-stop-listening" => {
      *state = VoiceState::Standby;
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
      return Ok(());
    }
    "programmatic-switch-chat" => {
      *state = VoiceState::Chat;
      tts_service
        .lock()
        .await
        .play_audio_file("audio/switching_chat.wav")
        .await?;
      return Ok(());
    }
    "programmatic-exit-chat" => {
      if matches!(state, VoiceState::Chat) {
        *state = VoiceState::WaitingCommand(Instant::now());
        tts_service
          .lock()
          .await
          .play_audio_file("audio/exit_chat.wav")
          .await?;
      }
      return Ok(());
    }
    "programmatic-stop" => {
      *state = VoiceState::Standby;
      tts_service.lock().await.stop_speech().await;
      VoiceEnabled.store(false, Ordering::SeqCst);
      tts_service
        .lock()
        .await
        .play_audio_file("audio/roger_that.wav")
        .await?;
      logger.debug("Speech and AI stopped successfully");
      return Ok(());
    }
    _ => {
      let cmdContext = CommandExecutionContext {
        app_handle: context.app_handle.clone(),
        language: context.language.clone(),
        voice_input: context.voice_input.clone(),
      };
      if let Some(result) = command_service
        .lock()
        .await
        .executeSpecificCommand(&command, cmdContext)
        .await
      {
        logger.debug(&format!(
          "Programmatic command executed: {}",
          result.message
        ));
      }
    }
  }
  Ok(())
}
