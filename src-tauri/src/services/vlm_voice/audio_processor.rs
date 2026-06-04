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
  appHandle: AppHandle,
  config: VoiceConfig,
  ttsService: Arc<TokioMutex<TtsService>>,
  sttService: Arc<TokioMutex<SttService>>,
  vlmService: Arc<TokioMutex<VlmService>>,
  vlmCommandService: Arc<TokioMutex<VlmCommandService>>,
  initialState: VlmVoiceState,
  vlmCaptureState: VlmCaptureState,
  commandService: Arc<TokioMutex<CommandService>>,
  logger: Logger,
) -> Result<(), String> {
  let loggerClone = logger.clone();

  let mut audioCapture = AudioCaptureHelper::new(loggerClone.clone());

  let (audioTx, mut audioRx) = unbounded_channel::<AudioCaptureResult>();

  audioCapture
    .startCapture(AudioCaptureMode::MicrophoneOnly, audioTx, None)
    .await
    .map_err(|e| format!("Failed to start audio capture: {}", e))?;

  loggerClone.debug("VLM audio recognition started");

  let mut state = initialState;
  let mut audioProcessor = ContinuousSpeechProcessor::newWithSource(16000, true, false);

  while listening.load(Ordering::SeqCst) {
    if let Ok(audioResult) = audioRx.try_recv() {
      let isCommandMode = matches!(state, VlmVoiceState::VlmStandby);
      audioProcessor.setMode(isCommandMode);

      if let Some(microphoneData) = audioResult.microphoneData {
        match audioProcessor.processAudioChunk(&microphoneData).await {
          Ok(Some(processedAudio)) => {
            let mut stt = sttService.lock().await;

            match stt.recognizeSpeech(&processedAudio).await {
              Ok(recognizedText) if !recognizedText.is_empty() => {
                loggerClone.debug(&format!(
                  "VLM recognized from microphone: {}",
                  recognizedText
                ));

                handle_recognized_text(
                  &recognizedText,
                  &config,
                  &mut state,
                  &appHandle,
                  &ttsService,
                  &vlmService,
                  &vlmCommandService,
                  vlmCaptureState.clone(),
                  &commandService,
                  &loggerClone,
                )
                .await?;
              }
              Ok(_) => {}
              Err(e) => {
                if e != "STT service not initialized" {
                  loggerClone.error(&format!("STT recognition error on microphone: {}", e));
                }
              }
            }
          }
          Ok(None) => {}
          Err(e) => {
            loggerClone.error(&format!("Audio processing error: {}", e));
          }
        }
      }
    }

    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
  }

  audioCapture.stopCapture();
  loggerClone.debug("VLM audio processing stopped");

  Ok(())
}
