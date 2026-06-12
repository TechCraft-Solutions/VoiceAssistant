use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::AppHandle;
use tokio::sync::{mpsc::unbounded_channel, Mutex as TokioMutex};

use crate::helpers::audio_capture::{AudioCaptureHelper, AudioCaptureMode, AudioCaptureResult};
use crate::helpers::debug_logger::Logger;
use crate::models::voice_config::VoiceConfig;
use crate::services::command::CommandService;
use crate::services::stt::SttService;
use crate::services::tts::TtsService;
use crate::services::vlm::VlmService;
use crate::services::vlm_command::VlmCommandService;
use crate::services::voice_helpers::{AudioProcessor, ContinuousSpeechProcessor};

use super::service::{VlmCaptureState, VlmVoiceState};
use super::text_handler::handle_recognized_text;

pub async fn process_audio_stream(
  listening: Arc<AtomicBool>,
  app_handle: AppHandle,
  config: VoiceConfig,
  tts_service: Arc<TokioMutex<TtsService>>,
  stt_service: Arc<TokioMutex<SttService>>,
  vlm_service: Arc<TokioMutex<VlmService>>,
  vlm_command_service: Arc<TokioMutex<VlmCommandService>>,
  initial_state: VlmVoiceState,
  vlmCaptureState: VlmCaptureState,
  command_service: Arc<TokioMutex<CommandService>>,
  logger: Logger,
) -> Result<(), String> {
  let logger_clone = logger.clone();

  let mut audioCapture = AudioCaptureHelper::new(logger_clone.clone());

  let (audioTx, mut audioRx) = unbounded_channel::<AudioCaptureResult>();

  audioCapture
    .startCapture(AudioCaptureMode::MicrophoneOnly, audioTx, None)
    .await
    .map_err(|e| format!("Failed to start audio capture: {}", e))?;

  logger_clone.debug("VLM audio recognition started");

  let mut state = initial_state;
  let mut audioProcessor =
    ContinuousSpeechProcessor::newWithSource(16000, true, false, logger_clone.clone());

  while listening.load(Ordering::SeqCst) {
    if let Ok(audioResult) = audioRx.try_recv() {
      let isCommandMode = matches!(state, VlmVoiceState::VlmStandby);
      audioProcessor.setMode(isCommandMode);

      if let Some(microphoneData) = audioResult.microphoneData {
        match audioProcessor.processAudioChunk(&microphoneData).await {
          Ok(Some(processedAudio)) => {
            let mut stt = stt_service.lock().await;

            match stt.recognize_speech(&processedAudio).await {
              Ok(recognizedText) if !recognizedText.is_empty() => {
                logger_clone.debug(&format!(
                  "VLM recognized from microphone: {}",
                  recognizedText
                ));

                handle_recognized_text(
                  &recognizedText,
                  &config,
                  &mut state,
                  &app_handle,
                  &tts_service,
                  &vlm_service,
                  &vlm_command_service,
                  vlmCaptureState.clone(),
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

  audioCapture.stopCapture();
  logger_clone.debug("VLM audio processing stopped");

  Ok(())
}
