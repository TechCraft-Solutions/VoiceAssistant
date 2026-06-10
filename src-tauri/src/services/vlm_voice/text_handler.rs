use std::sync::Arc;
use tauri::AppHandle;
use tokio::sync::Mutex as TokioMutex;

use crate::helpers::debug_logger::Logger;
use crate::models::voice_config::VoiceConfig;
use crate::services::command::CommandService;
use crate::services::tts::TtsService;
use crate::services::vlm::VlmService;
use crate::services::vlm_command::VlmCommandService;

use super::service::{VlmCaptureState, VlmVoiceState};
use crate::services::voice_common::VoiceCommon;

pub async fn handle_recognized_text(
  text: &str,
  config: &VoiceConfig,
  state: &mut VlmVoiceState,
  app_handle: &AppHandle,
  tts_service: &Arc<TokioMutex<TtsService>>,
  vlm_service: &Arc<TokioMutex<VlmService>>,
  vlm_command_service: &Arc<TokioMutex<VlmCommandService>>,
  vlm_capture_state: VlmCaptureState,
  command_service: &Arc<TokioMutex<CommandService>>,
  logger: &Logger,
) -> Result<(), String> {
  let _text_lower = VoiceCommon::normalize_text(text);

  match state {
    VlmVoiceState::VlmStandby => {
      if VoiceCommon::check_wake_word(text, config) {
        *state = VlmVoiceState::VlmChat;
        let tts = tts_service.clone();
        tokio::spawn(async move {
          let tts_locked = tts.lock().await;
          let _ = tts_locked
            .play_audio_file("audio/switching_vlm_chat.wav")
            .await;
        });
        return Ok(());
      }
    }
    VlmVoiceState::VlmChat => {
      super::chat_handler::process_vlm_chat_mode(
        text,
        config,
        state,
        app_handle,
        tts_service,
        vlm_service,
        vlm_command_service,
        vlm_capture_state,
        command_service,
        logger,
      )
      .await?;
    }
  }

  Ok(())
}
