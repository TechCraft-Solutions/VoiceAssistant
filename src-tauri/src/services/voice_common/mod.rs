use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex as TokioMutex;

use crate::helpers::debug_logger::Logger;
use crate::models::command::Command;
use crate::models::voice_config::VoiceConfig;
use crate::services::command::{CommandExecutionContext, CommandService};
use crate::services::tts::TtsService;

pub mod base;

pub use base::{BaseVoiceService, VoiceServiceBase};

pub struct VoiceCommon;

impl VoiceCommon {
  pub fn extract_command_after_wake_word(text: &str, config: &VoiceConfig) -> String {
    let text_lower = text.to_lowercase();
    let wake_word_lower = config.wake_word.to_lowercase();

    let mut command_part = text_lower.clone();
    if let Some(pos) = command_part.find(&wake_word_lower) {
      command_part = command_part[pos + wake_word_lower.len()..]
        .trim()
        .to_string();
    }
    command_part
  }

  pub fn check_wake_word(text: &str, config: &VoiceConfig) -> bool {
    text
      .to_lowercase()
      .contains(&config.wake_word.to_lowercase())
  }

  pub fn normalize_text(text: &str) -> String {
    text.to_lowercase()
  }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VoiceModeState {
  Standby,
  WaitingCommand,
  Chat,
}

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
          .executeSpecificCommand(command, cmd_context)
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

  pub async fn execute_vlm_command(
    command: &Command,
    state: &mut VoiceModeState,
    app_handle: &AppHandle,
    tts_service: &Arc<TokioMutex<TtsService>>,
    listening: &Arc<AtomicBool>,
    vlm_enabled: &AtomicBool,
    _context: &CommandExecutionContext,
    logger: &Logger,
  ) -> Result<bool, String> {
    match command.id.as_str() {
      "programmatic-stop-listening" => {
        *state = VoiceModeState::Standby;
        listening.store(false, Ordering::SeqCst);
        let _ = app_handle.emit(
          "VlmVoskStateChanged",
          serde_json::json!({"isListening": false}),
        );
        let tts = tts_service.clone();
        tokio::spawn(async move {
          if let Ok(tts) = tts.try_lock() {
            let _ = tts.play_audio_file("audio/stop_listening.wav").await;
          }
        });
        logger.debug("VLM listening stopped via programmatic command");
        return Ok(true);
      }
      "programmatic-exit-vlm-chat" | "programmatic-exit-chat" => {
        if matches!(state, VoiceModeState::Chat) {
          *state = VoiceModeState::Standby;
          let tts = tts_service.clone();
          tokio::spawn(async move {
            if let Ok(tts) = tts.try_lock() {
              let _ = tts.play_audio_file("audio/exit_vlm_chat.wav").await;
            }
          });
          logger.debug("Exited VLM chat mode via programmatic command");
        }
        return Ok(true);
      }
      "programmatic-stop" => {
        *state = VoiceModeState::Standby;
        if let Ok(tts) = tts_service.try_lock() {
          tts.stop_speech().await;
        }
        vlm_enabled.store(false, Ordering::SeqCst);
        logger.debug("VLM service stopped via programmatic command");
        return Ok(true);
      }
      _ => {
        logger.debug(&format!("Unknown VLM programmatic command: {}", command.id));
      }
    }
    Ok(false)
  }
}
