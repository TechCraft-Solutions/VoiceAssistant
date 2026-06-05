use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::AppHandle;
use tokio::sync::{mpsc::unbounded_channel, Mutex as TokioMutex};
use tokio::time::Duration;

use crate::helpers::audio_capture::{AudioCaptureHelper, AudioCaptureMode, AudioCaptureResult};
use crate::helpers::debug_logger::Logger;
use crate::models::voice_config::VoiceConfig;
use crate::services::ai::AiService;
use crate::services::command::CommandService;
use crate::services::search::SearchService;
use crate::services::stt::SttService;
use crate::services::tts::TtsService;
use crate::services::voice_helpers::{
  updateStateTimeout, AudioProcessor, ContinuousSpeechProcessor,
};

use super::text_handler::handle_recognized_text;
use super::VoiceState;

pub async fn process_audio_stream(
  listening: Arc<AtomicBool>,
  app_handle: AppHandle,
  config: VoiceConfig,
  tts_service: Arc<TokioMutex<TtsService>>,
  ai_service: Arc<TokioMutex<AiService>>,
  command_service: Arc<TokioMutex<CommandService>>,
  search_service: Arc<TokioMutex<SearchService>>,
  stt_service: Arc<TokioMutex<SttService>>,
  initial_state: VoiceState,
  listen_to_app_audio: bool,
  microphone_enabled: bool,
  mut audioProcessor: ContinuousSpeechProcessor,
  logger: Logger,
  targetDevice: Option<String>,
) -> Result<(), String> {
  let logger_clone = logger.clone();

  let capture_mode = if listen_to_app_audio && microphone_enabled {
    AudioCaptureMode::MicrophoneAndApplication
  } else if listen_to_app_audio && !microphone_enabled {
    AudioCaptureMode::ApplicationOnly
  } else if microphone_enabled {
    AudioCaptureMode::MicrophoneOnly
  } else {
    return Err("No audio sources enabled".to_string());
  };

  let mut audioCapture = AudioCaptureHelper::new(logger_clone.clone());
  println!("🎵 VoiceService: System-wide audio capture enabled (no whitelist filtering)");

  let (audioTx, mut audioRx) = unbounded_channel::<AudioCaptureResult>();

  let isTauriStt = {
    let stt = stt_service.lock().await;
    stt.get_provider_name() == "Tauri STT"
  };

  if isTauriStt {
    logger_clone.debug("Tauri STT detected, skipping manual microphone capture in VoiceService");
    if listen_to_app_audio {
      audioCapture
        .startCapture(AudioCaptureMode::ApplicationOnly, audioTx, None)
        .await
        .map_err(|e| format!("Failed to start application audio capture: {}", e))?;
    }

    let mut stt = stt_service.lock().await;
    stt.start().await?;
  } else {
    audioCapture
      .startCapture(capture_mode, audioTx, targetDevice)
      .await
      .map_err(|e| format!("Failed to start audio capture: {}", e))?;
  }

  logger_clone.debug("Audio recognition started");

  let mut state = initial_state;
  let isApplicationOnly = listen_to_app_audio && !microphone_enabled;
  audioProcessor.setApplicationOnly(isApplicationOnly);
  audioProcessor.setModes(false, true);

  while listening.load(Ordering::SeqCst) {
    if let Ok(audioResult) = audioRx.try_recv() {
      let isCommandMode = matches!(state, VoiceState::WaitingCommand(_));
      let isWakeWordMode = matches!(state, VoiceState::Standby);
      audioProcessor.setModes(isCommandMode, isWakeWordMode);

      if let Some(microphoneData) = audioResult.microphoneData {
        match audioProcessor.processAudioChunk(&microphoneData).await {
          Ok(Some(processedAudio)) => {
            let mut stt = stt_service.lock().await;

            match stt.recognize_speech(&processedAudio).await {
              Ok(recognizedText) if !recognizedText.is_empty() => {
                logger_clone.debug(&format!("🎤 Microphone STT: {}", recognizedText));

                if let Err(e) = handle_recognized_text(
                  &recognizedText,
                  &config,
                  &mut state,
                  &app_handle,
                  &tts_service,
                  &ai_service,
                  &command_service,
                  &search_service,
                  &listening,
                  logger_clone.clone(),
                )
                .await
                {
                  logger_clone.error(&format!("Wake word handler error: {}", e));
                }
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

      if let Some(applicationData) = audioResult.applicationData {
        static APP_AUDIO_COUNTER: std::sync::atomic::AtomicU32 =
          std::sync::atomic::AtomicU32::new(0);
        let counter = APP_AUDIO_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        if counter % 500 == 0 {
          logger_clone.debug(&format!(
            "🔊 Processing application audio data for speech recognition - samples: {}",
            applicationData.len()
          ));
        }

        match audioProcessor.processAudioChunk(&applicationData).await {
          Ok(Some(processedAudio)) => {
            logger_clone.debug(&format!(
              "Processing application audio chunk: {} samples",
              processedAudio.len()
            ));
            let mut stt = stt_service.lock().await;

            match stt.recognize_speech(&processedAudio).await {
              Ok(recognizedText) if !recognizedText.is_empty() => {
                logger_clone.debug(&format!("🎙️ Application audio STT: '{}'", recognizedText));

                if let Err(e) = handle_recognized_text(
                  &recognizedText,
                  &config,
                  &mut state,
                  &app_handle,
                  &tts_service,
                  &ai_service,
                  &command_service,
                  &search_service,
                  &listening,
                  logger_clone.clone(),
                )
                .await
                {
                  logger_clone.error(&format!("Wake word handler error: {}", e));
                }
              }
              Ok(_) => {
                logger_clone.debug("STT returned empty result for application audio");
              }
              Err(e) => {
                if e != "STT service not initialized" {
                  logger_clone.error(&format!("STT recognition error on application: {}", e));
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

    updateStateTimeout(&mut state, &config, &app_handle)?;

    tokio::time::sleep(Duration::from_millis(10)).await;
  }

  audioCapture.stopCapture();
  logger_clone.debug("Audio recognition stopped");

  Ok(())
}
