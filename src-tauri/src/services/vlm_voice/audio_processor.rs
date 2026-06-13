use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::AppHandle;
use tokio::sync::{mpsc::unbounded_channel, Mutex as TokioMutex};

use crate::constants::SAMPLE_RATE;
use crate::helpers::audio_capture::{AudioCaptureHelper, AudioCaptureMode, AudioCaptureResult};
use crate::helpers::debug_logger::Logger;
use crate::models::voice_config::VoiceConfig;
use crate::services::command::CommandService;
use crate::services::stt::SttService;
use crate::services::tts::TtsService;
use crate::services::vlm::VlmService;
use crate::services::vlm_command::VlmCommandService;
use crate::services::voice_helpers::{AudioProcessor, ContinuousSpeechProcessor};

use super::service::{VlmCaptureState, VlmVoiceService, VlmVoiceState};

pub async fn process_audio_stream(
  listening: Arc<AtomicBool>,
  app_handle: AppHandle,
  config: VoiceConfig,
  tts_service: Arc<TokioMutex<TtsService>>,
  stt_service: Arc<TokioMutex<SttService>>,
  vlm_service: Arc<TokioMutex<VlmService>>,
  vlm_command_service: Arc<TokioMutex<VlmCommandService>>,
  initial_state: VlmVoiceState,
  vlm_capture_state: VlmCaptureState,
  command_service: Arc<TokioMutex<CommandService>>,
  logger: Logger,
) -> Result<(), String> {
  let logger_clone = logger.clone();

  let mut audio_capture = AudioCaptureHelper::new(logger_clone.clone());

  let (audio_tx, mut audio_rx) = unbounded_channel::<AudioCaptureResult>();

  audio_capture
    .start_capture(AudioCaptureMode::MicrophoneOnly, audio_tx, None)
    .await
    .map_err(|e| format!("Failed to start audio capture: {}", e))?;

  logger_clone.debug("VLM audio recognition started");

  let mut state = initial_state;
  let mut audio_processor =
    ContinuousSpeechProcessor::new_with_source(SAMPLE_RATE, true, false, logger_clone.clone());

  while listening.load(Ordering::SeqCst) {
    if let Ok(audio_result) = audio_rx.try_recv() {
      let is_command_mode = matches!(state, VlmVoiceState::VlmStandby);
      audio_processor.set_mode(is_command_mode);

      if let Some(microphone_data) = audio_result.microphone_data {
        match audio_processor.process_audio_chunk(&microphone_data).await {
          Ok(Some(processed_audio)) => {
            let mut stt = stt_service.lock().await;

            match stt.recognize_speech(&processed_audio).await {
              Ok(recognized_text) if !recognized_text.is_empty() => {
                logger_clone.debug(&format!(
                  "VLM recognized from microphone: {}",
                  recognized_text
                ));

                VlmVoiceService::handle_recognized_text(
                  &recognized_text,
                  &config,
                  &mut state,
                  &app_handle,
                  &tts_service,
                  &vlm_service,
                  &vlm_command_service,
                  vlm_capture_state.clone(),
                  &command_service,
                  &logger_clone,
                )
                .await?;
              }
              Ok(_) => {}
              Err(e) => {
                if e != "STT service not initialized" {
                  logger_clone.error(&format!("STT recognition error on microphone: {}", e));
                }
              }
            }
          }
          Ok(None) => {}
          Err(e) => {
            logger_clone.error(&format!("Audio processing error: {}", e));
          }
        }
      }
    }

    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
  }

  audio_capture.stop_capture();
  logger_clone.debug("VLM audio processing stopped");

  Ok(())
}
