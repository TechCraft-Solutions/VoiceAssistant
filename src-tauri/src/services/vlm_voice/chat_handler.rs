use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex as TokioMutex;

use crate::helpers::common::CommonHelper;
use crate::helpers::debug_logger::Logger;
use crate::helpers::screenshot::ScreenshotHelper;
use crate::models::response::Status;
use crate::models::voice_config::VoiceConfig;
use crate::services::command::CommandService;
use crate::services::tts::TtsService;
use crate::services::vlm::VlmService;
use crate::services::vlm_command::VlmCommandService;

use super::{CaptureMode, VlmVoiceState, VLM_VOICE_ENABLED};
use crate::services::voice_common::VoiceCommon;

async fn execute_vlm_programmatic_command(
  command_id: &str,
  state: &mut VlmVoiceState,
  app_handle: &AppHandle,
  tts_service: &Arc<TokioMutex<TtsService>>,
  vlm_enabled: &std::sync::atomic::AtomicBool,
  logger: &Logger,
) -> bool {
  match command_id {
    "programmatic-stop-listening" => {
      *state = VlmVoiceState::VlmStandby;
      let _ = app_handle.emit(
        "VlmVoskStateChanged",
        serde_json::json!({"isListening": false}),
      );
      let tts_clone = tts_service.clone();
      tokio::spawn(async move {
        if let Ok(tts) = tts_clone.try_lock() {
          let _ = tts.play_audio_file("audio/stop_listening.wav").await;
        }
      });
      logger.debug("VLM listening stopped via programmatic command");
      true
    }
    "programmatic-exit-vlm-chat" | "programmatic-exit-chat" => {
      if matches!(state, VlmVoiceState::VlmChat) {
        *state = VlmVoiceState::VlmStandby;
        let tts_clone = tts_service.clone();
        tokio::spawn(async move {
          if let Ok(tts) = tts_clone.try_lock() {
            let _ = tts.play_audio_file("audio/exit_vlm_chat.wav").await;
          }
        });
        logger.debug("VLM chat mode exited via programmatic command");
      }
      true
    }
    "programmatic-stop" => {
      *state = VlmVoiceState::VlmStandby;
      if let Ok(tts) = tts_service.try_lock() {
        tts.stop_speech().await;
      }
      vlm_enabled.store(false, Ordering::SeqCst);
      logger.debug("VLM service stopped via programmatic command");
      true
    }
    _ => false,
  }
}

pub async fn process_vlm_chat_mode(
  text: &str,
  config: &VoiceConfig,
  state: &mut VlmVoiceState,
  app_handle: &AppHandle,
  tts_service: &Arc<TokioMutex<TtsService>>,
  vlm_service: &Arc<TokioMutex<VlmService>>,
  vlm_command_service: &Arc<TokioMutex<VlmCommandService>>,
  vlm_capture_state: super::VlmCaptureState,
  command_service: &Arc<TokioMutex<CommandService>>,
  logger: &Logger,
) -> Result<(), String> {
  let text_lower = VoiceCommon::normalize_text(text);

  let commands = command_service.lock().await.get_commands();

  for command in commands {
    if command.is_programmatic {
      for phrase in &command.trigger_phrases {
        if phrase.language == config.selected_language
          && text_lower.contains(&phrase.phrase.to_lowercase())
        {
          if execute_vlm_programmatic_command(
            &command.id,
            state,
            app_handle,
            tts_service,
            &VLM_VOICE_ENABLED,
            logger,
          )
          .await
          {
            return Ok(());
          }
        }
      }
    }
  }

  process_vlm_chat_query(
    text,
    vlm_service,
    vlm_command_service,
    tts_service,
    vlm_capture_state,
    logger,
  )
  .await
}

pub async fn process_vlm_chat_query(
  text: &str,
  vlm_service: &Arc<TokioMutex<VlmService>>,
  vlm_command_service: &Arc<TokioMutex<VlmCommandService>>,
  tts_service: &Arc<TokioMutex<TtsService>>,
  vlm_capture_state: super::VlmCaptureState,
  logger: &Logger,
) -> Result<(), String> {
  let screenshot_helper = ScreenshotHelper::new(logger.clone());
  let image_data = match vlm_capture_state.capture_mode {
    CaptureMode::SpecificWindow => {
      screenshot_helper
        .capture_window(vlm_capture_state.window_id)
        .await?
    }
    CaptureMode::EntireScreen => screenshot_helper.capture_screen().await?,
  };

  logger.debug(&format!("Processing VLM chat query: '{}'", text));

  let vlm_service_clone = vlm_service.clone();
  let vlm_command_service_clone = vlm_command_service.clone();
  let tts_service_clone = tts_service.clone();
  let logger_clone = logger.clone();
  let user_query = text.to_string();
  let image_data = image_data.clone();

  tokio::spawn(async move {
    let mut vlm_lock = vlm_service_clone.lock().await;
    let response = vlm_lock.generate_with_image(&user_query, &image_data).await;

    match response.status {
      Status::Success => {
        let text_response = response.data;
        let vlm_command_service_lock = vlm_command_service_clone.lock().await;
        let _ = vlm_command_service_lock
          .execute_command(&text_response)
          .await;

        if VLM_VOICE_ENABLED.load(Ordering::SeqCst) {
          let common_helper = CommonHelper::new(logger_clone.clone());
          let cleaned_text = common_helper.clean_markdown_for_tts(&text_response);
          let mut tts_lock = tts_service_clone.lock().await;
          let _ = tts_lock.speak(&cleaned_text, "text").await;
        }
      }
      Status::Error => {
        logger_clone.error(&format!("VLM query failed: {}", response.message));
      }
      _ => {}
    }
  });

  Ok(())
}
