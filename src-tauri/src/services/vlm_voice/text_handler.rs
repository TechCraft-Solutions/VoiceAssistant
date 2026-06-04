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

pub async fn handle_recognized_text(
  text: &str,
  config: &VoiceConfig,
  state: &mut VlmVoiceState,
  appHandle: &AppHandle,
  ttsService: &Arc<TokioMutex<TtsService>>,
  vlmService: &Arc<TokioMutex<VlmService>>,
  vlmCommandService: &Arc<TokioMutex<VlmCommandService>>,
  vlmCaptureState: VlmCaptureState,
  commandService: &Arc<TokioMutex<CommandService>>,
  logger: &Logger,
) -> Result<(), String> {
  let textLower = text.to_lowercase();

  match state {
    VlmVoiceState::VlmStandby => {
      if textLower.contains(&config.wakeWord.to_lowercase()) {
        *state = VlmVoiceState::VlmChat;
        let tts = ttsService.clone();
        tokio::spawn(async move {
          let ttsLocked = tts.lock().await;
          let _ = ttsLocked
            .playAudioFile("audio/switching_vlm_chat.wav")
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
        appHandle,
        ttsService,
        vlmService,
        vlmCommandService,
        vlmCaptureState,
        commandService,
        logger,
      )
      .await?;
    }
  }

  Ok(())
}
