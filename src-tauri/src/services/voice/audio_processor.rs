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
  appHandle: AppHandle,
  config: VoiceConfig,
  ttsService: Arc<TokioMutex<TtsService>>,
  aiService: Arc<TokioMutex<AiService>>,
  commandService: Arc<TokioMutex<CommandService>>,
  searchService: Arc<TokioMutex<SearchService>>,
  sttService: Arc<TokioMutex<SttService>>,
  initialState: VoiceState,
  listenToAppAudio: bool,
  microphoneEnabled: bool,
  mut audioProcessor: ContinuousSpeechProcessor,
  logger: Logger,
  targetDevice: Option<String>,
) -> Result<(), String> {
  let loggerClone = logger.clone();

  let captureMode = if listenToAppAudio && microphoneEnabled {
    AudioCaptureMode::MicrophoneAndApplication
  } else if listenToAppAudio && !microphoneEnabled {
    AudioCaptureMode::ApplicationOnly
  } else if microphoneEnabled {
    AudioCaptureMode::MicrophoneOnly
  } else {
    return Err("No audio sources enabled".to_string());
  };

  let mut audioCapture = AudioCaptureHelper::new(loggerClone.clone());
  println!("🎵 VoiceService: System-wide audio capture enabled (no whitelist filtering)");

  let (audioTx, mut audioRx) = unbounded_channel::<AudioCaptureResult>();

  let isTauriStt = {
    let stt = sttService.lock().await;
    stt.getProviderName() == "Tauri STT"
  };

  if isTauriStt {
    loggerClone.debug("Tauri STT detected, skipping manual microphone capture in VoiceService");
    if listenToAppAudio {
      audioCapture
        .startCapture(AudioCaptureMode::ApplicationOnly, audioTx, None)
        .await
        .map_err(|e| format!("Failed to start application audio capture: {}", e))?;
    }

    let mut stt = sttService.lock().await;
    stt.start().await?;
  } else {
    audioCapture
      .startCapture(captureMode, audioTx, targetDevice)
      .await
      .map_err(|e| format!("Failed to start audio capture: {}", e))?;
  }

  loggerClone.debug("Audio recognition started");

  let mut state = initialState;
  let isApplicationOnly = listenToAppAudio && !microphoneEnabled;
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
            let mut stt = sttService.lock().await;

            match stt.recognizeSpeech(&processedAudio).await {
              Ok(recognizedText) if !recognizedText.is_empty() => {
                loggerClone.debug(&format!("🎤 Microphone STT: {}", recognizedText));

                handle_recognized_text(
                  &recognizedText,
                  &config,
                  &mut state,
                  &appHandle,
                  &ttsService,
                  &aiService,
                  &commandService,
                  &searchService,
                  &listening,
                  loggerClone.clone(),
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

      if let Some(applicationData) = audioResult.applicationData {
        static AppAudioCounter: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let counter = AppAudioCounter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        if counter % 500 == 0 {
          loggerClone.debug(&format!(
            "🔊 Processing application audio data for speech recognition - samples: {}",
            applicationData.len()
          ));
        }

        match audioProcessor.processAudioChunk(&applicationData).await {
          Ok(Some(processedAudio)) => {
            loggerClone.debug(&format!(
              "Processing application audio chunk: {} samples",
              processedAudio.len()
            ));
            let mut stt = sttService.lock().await;

            match stt.recognizeSpeech(&processedAudio).await {
              Ok(recognizedText) if !recognizedText.is_empty() => {
                loggerClone.debug(&format!("🎙️ Application audio STT: '{}'", recognizedText));

                handle_recognized_text(
                  &recognizedText,
                  &config,
                  &mut state,
                  &appHandle,
                  &ttsService,
                  &aiService,
                  &commandService,
                  &searchService,
                  &listening,
                  loggerClone.clone(),
                )
                .await?;
              }
              Ok(_) => {
                loggerClone.debug("STT returned empty result for application audio");
              }
              Err(e) => {
                if e != "STT service not initialized" {
                  loggerClone.error(&format!("STT recognition error on application: {}", e));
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

    updateStateTimeout(&mut state, &config, &appHandle)?;

    tokio::time::sleep(Duration::from_millis(10)).await;
  }

  audioCapture.stopCapture();
  loggerClone.debug("Audio recognition stopped");

  Ok(())
}
