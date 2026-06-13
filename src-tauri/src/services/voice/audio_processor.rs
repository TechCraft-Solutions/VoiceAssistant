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
use crate::services::voice_helpers::{AudioProcessor, ContinuousSpeechProcessor};

use super::service::VoiceService;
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
  mut audio_processor: ContinuousSpeechProcessor,
  logger: Logger,
  target_device: Option<String>,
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

  let mut audio_capture = AudioCaptureHelper::new(logger_clone.clone());
  logger_clone.debug("VoiceService: System-wide audio capture enabled (no whitelist filtering)");

  let (audio_tx, mut audio_rx) = unbounded_channel::<AudioCaptureResult>();

  let is_tauri_stt = {
    let stt = stt_service.lock().await;
    stt.get_provider_name() == "Tauri STT"
  };

  if is_tauri_stt {
    logger_clone.debug("Tauri STT detected, skipping manual microphone capture in VoiceService");
    if listen_to_app_audio {
      audio_capture
        .start_capture(AudioCaptureMode::ApplicationOnly, audio_tx, None)
        .await
        .map_err(|e| format!("Failed to start application audio capture: {}", e))?;
    }

    let mut stt = stt_service.lock().await;
    stt.start().await?;
  } else {
    audio_capture
      .start_capture(capture_mode, audio_tx, target_device)
      .await
      .map_err(|e| format!("Failed to start audio capture: {}", e))?;
  }

  logger_clone.debug("Audio recognition started");

  let mut state = initial_state;
  let is_application_only = listen_to_app_audio && !microphone_enabled;
  audio_processor.set_application_only(is_application_only);
  audio_processor.set_modes(false, true);

  while listening.load(Ordering::SeqCst) {
    if let Ok(audio_result) = audio_rx.try_recv() {
      let is_command_mode = matches!(state, VoiceState::WaitingCommand(_));
      let is_wake_word_mode = matches!(state, VoiceState::Standby);
      audio_processor.set_modes(is_command_mode, is_wake_word_mode);

      if let Some(microphone_data) = audio_result.microphone_data {
        match audio_processor.process_audio_chunk(&microphone_data).await {
          Ok(Some(processed_audio)) => {
            let mut stt = stt_service.lock().await;

            match stt.recognize_speech(&processed_audio).await {
              Ok(recognized_text) if !recognized_text.is_empty() => {
                logger_clone.debug(&format!("Microphone STT: {}", recognized_text));

                if let Err(e) = VoiceService::handle_recognized_text(
                  &recognized_text,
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

      if let Some(application_data) = audio_result.application_data {
        static APP_AUDIO_COUNTER: std::sync::atomic::AtomicU32 =
          std::sync::atomic::AtomicU32::new(0);
        let counter = APP_AUDIO_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        if counter.is_multiple_of(500) {
          logger_clone.debug(&format!(
            "Processing application audio data for speech recognition - samples: {}",
            application_data.len()
          ));
        }

        match audio_processor.process_audio_chunk(&application_data).await {
          Ok(Some(processed_audio)) => {
            logger_clone.debug(&format!(
              "Processing application audio chunk: {} samples",
              processed_audio.len()
            ));
            let mut stt = stt_service.lock().await;

            match stt.recognize_speech(&processed_audio).await {
              Ok(recognized_text) if !recognized_text.is_empty() => {
                logger_clone.debug(&format!("Application audio STT: '{}'", recognized_text));

                if let Err(e) = VoiceService::handle_recognized_text(
                  &recognized_text,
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

    tokio::time::sleep(Duration::from_millis(10)).await;
  }

  audio_capture.stop_capture();
  logger_clone.debug("Audio recognition stopped");

  Ok(())
}
