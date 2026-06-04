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

pub async fn process_vlm_chat_mode(
  text: &str,
  config: &VoiceConfig,
  state: &mut VlmVoiceState,
  appHandle: &AppHandle,
  ttsService: &Arc<TokioMutex<TtsService>>,
  vlmService: &Arc<TokioMutex<VlmService>>,
  vlmCommandService: &Arc<TokioMutex<VlmCommandService>>,
  vlmCaptureState: super::VlmCaptureState,
  commandService: &Arc<TokioMutex<CommandService>>,
  logger: &Logger,
) -> Result<(), String> {
  let programmatic_result = handle_vlm_chat_programmatic_commands(
    text,
    config,
    state,
    appHandle,
    ttsService,
    commandService,
    logger,
  )
  .await?;

  if programmatic_result {
    return Ok(());
  }

  process_vlm_chat_query(
    text,
    vlmService,
    vlmCommandService,
    ttsService,
    vlmCaptureState,
    logger,
  )
  .await
}

pub async fn handle_vlm_chat_programmatic_commands(
  text: &str,
  config: &VoiceConfig,
  state: &mut VlmVoiceState,
  appHandle: &AppHandle,
  ttsService: &Arc<TokioMutex<TtsService>>,
  commandService: &Arc<TokioMutex<CommandService>>,
  logger: &Logger,
) -> Result<bool, String> {
  let commands = commandService.lock().await.getCommands();

  for command in commands {
    if command.isProgrammatic {
      for phrase in &command.triggerPhrases {
        if phrase.language == config.selectedLanguage
          && text.to_lowercase().contains(&phrase.phrase.to_lowercase())
        {
          match command.id.as_str() {
            "programmatic-stop-listening" => {
              logger.debug("Stopping VLM listening");
              *state = VlmVoiceState::VlmStandby;
              let _ = appHandle.emit(
                "VlmVoskStateChanged",
                serde_json::json!({"isListening": false}),
              );
              let ttsClone = ttsService.clone();
              tokio::spawn(async move {
                if let Ok(tts) = ttsClone.try_lock() {
                  let _ = tts.playAudioFile("audio/stop_listening.wav").await;
                }
              });
              return Ok(true);
            }
            "programmatic-exit-vlm-chat" => {
              if matches!(state, VlmVoiceState::VlmChat) {
                logger.debug("Exiting VLM chat mode");
                *state = VlmVoiceState::VlmStandby;
                let ttsClone = ttsService.clone();
                tokio::spawn(async move {
                  if let Ok(tts) = ttsClone.try_lock() {
                    let _ = tts.playAudioFile("audio/exit_vlm_chat.wav").await;
                  }
                });
              }
              return Ok(true);
            }
            "programmatic-stop" => {
              logger.debug("Stopping VLM completely");
              *state = VlmVoiceState::VlmStandby;
              if let Ok(tts) = ttsService.try_lock() {
                tts.stopSpeech().await;
              }
              VLM_VOICE_ENABLED.store(false, Ordering::SeqCst);
              return Ok(true);
            }
            _ => {
              logger.debug(&format!(
                "Unhandled programmatic command in VLM chat: {}",
                command.id
              ));
            }
          }
        }
      }
    }
  }

  Ok(false)
}

pub async fn process_vlm_chat_query(
  text: &str,
  vlmService: &Arc<TokioMutex<VlmService>>,
  vlmCommandService: &Arc<TokioMutex<VlmCommandService>>,
  ttsService: &Arc<TokioMutex<TtsService>>,
  vlmCaptureState: super::VlmCaptureState,
  logger: &Logger,
) -> Result<(), String> {
  let imageData = match vlmCaptureState.captureMode {
    CaptureMode::SpecificWindow => {
      ScreenshotHelper::captureWindow(vlmCaptureState.windowId).await?
    }
    CaptureMode::EntireScreen => ScreenshotHelper::captureScreen().await?,
  };

  logger.debug(&format!("Processing VLM chat query: '{}'", text));

  let vlmServiceClone = vlmService.clone();
  let vlmCommandServiceClone = vlmCommandService.clone();
  let ttsServiceClone = ttsService.clone();
  let userQuery = text.to_string();
  let imageData = imageData.clone();

  tokio::spawn(async move {
    let mut vlmLock = vlmServiceClone.lock().await;
    let response = vlmLock.generateWithImage(&userQuery, &imageData).await;

    match response.status {
      Status::Success => {
        let textResponse = response.data;
        let vlmCommandServiceLock = vlmCommandServiceClone.lock().await;
        let _ = vlmCommandServiceLock.executeCommand(&textResponse).await;

        if VLM_VOICE_ENABLED.load(Ordering::SeqCst) {
          let cleanedText = CommonHelper::cleanMarkdownForTts(&textResponse);
          let mut ttsLock = ttsServiceClone.lock().await;
          let _ = ttsLock.speak(&cleanedText, "text").await;
        }
      }
      Status::Error => {
        eprintln!("VLM query failed: {}", response.message);
      }
      _ => {}
    }
  });

  Ok(())
}
