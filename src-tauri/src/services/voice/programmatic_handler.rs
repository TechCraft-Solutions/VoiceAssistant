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
  appHandle: &AppHandle,
  ttsService: &Arc<TokioMutex<TtsService>>,
  commandService: &Arc<TokioMutex<CommandService>>,
  listening: &Arc<AtomicBool>,
  context: &CommandExecutionContext,
  logger: &Logger,
) -> Result<(), String> {
  match command.id.as_str() {
    "programmatic-stop-listening" => {
      *state = VoiceState::Standby;
      listening.store(false, Ordering::SeqCst);
      let _ = appHandle.emit(
        "VoskStateChanged",
        serde_json::json!({"isListening": false}),
      );
      ttsService
        .lock()
        .await
        .playAudioFile("audio/stop_listening.wav")
        .await?;
      return Ok(());
    }
    "programmatic-switch-chat" => {
      *state = VoiceState::Chat;
      ttsService
        .lock()
        .await
        .playAudioFile("audio/switching_chat.wav")
        .await?;
      return Ok(());
    }
    "programmatic-exit-chat" => {
      if matches!(state, VoiceState::Chat) {
        *state = VoiceState::WaitingCommand(Instant::now());
        ttsService
          .lock()
          .await
          .playAudioFile("audio/exit_chat.wav")
          .await?;
      }
      return Ok(());
    }
    "programmatic-stop" => {
      *state = VoiceState::Standby;
      ttsService.lock().await.stopSpeech().await;
      VoiceEnabled.store(false, Ordering::SeqCst);
      ttsService
        .lock()
        .await
        .playAudioFile("audio/roger_that.wav")
        .await?;
      logger.debug("Speech and AI stopped successfully");
      return Ok(());
    }
    _ => {
      let cmdContext = CommandExecutionContext {
        appHandle: context.appHandle.clone(),
        language: context.language.clone(),
        voiceInput: context.voiceInput.clone(),
      };
      if let Some(result) = commandService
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
