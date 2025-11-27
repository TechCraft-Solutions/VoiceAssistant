/* sys lib */
use std::sync::Arc;
use tokio::sync::Mutex;

/* models */
use crate::models::response::{Response, Status};

/* services */
use crate::services::voice::{CaptureMode, VoiceService};

/* helpers */
use crate::helpers::debug_logger::Logger;

#[allow(non_snake_case)]
pub struct VoiceController {
  pub voiceService: Arc<Mutex<VoiceService>>,
  logger: Logger,
}

impl VoiceController {
  #[allow(non_snake_case)]
  pub fn new(voiceService: Arc<Mutex<VoiceService>>, logger: Logger) -> Self {
    Self {
      voiceService,
      logger,
    }
  }

  #[allow(non_snake_case)]
  pub async fn startVoiceRecognition(&self) -> Response {
    self.logger.debug("Controller: Starting voice recognition");

    let mut service = self.voiceService.lock().await;
    let result = service.startRecognition().await;
    if result.status == Status::Success {
      self.logger.success(&format!(
        "Controller: Voice recognition started - {}",
        result.message
      ));
    } else {
      self.logger.error(&format!(
        "Controller: Failed to start voice recognition - {}",
        result.message
      ));
    }

    result
  }

  #[allow(non_snake_case)]
  pub async fn startVoiceRecognitionWithAudioMode(&self, listenToAppAudio: bool) -> Response {
    self.logger.debug(&format!(
      "Controller: Starting voice recognition with audio mode: {}",
      if listenToAppAudio {
        "microphone + application"
      } else {
        "microphone only"
      }
    ));

    let mut service = self.voiceService.lock().await;
    let result = service
      .startRecognitionWithAudioMode(listenToAppAudio)
      .await;
    if result.status == Status::Success {
      self.logger.success(&format!(
        "Controller: Voice recognition started with audio mode - {}",
        result.message
      ));
    } else {
      self.logger.error(&format!(
        "Controller: Failed to start voice recognition with audio mode - {}",
        result.message
      ));
    }

    result
  }

  #[allow(non_snake_case)]
  pub async fn stopVoiceRecognition(&self) -> Response {
    self.logger.debug("Controller: Stopping voice recognition");

    let mut recognizer = self.voiceService.lock().await;
    let result = recognizer.stopRecognition().await;
    if result.status == Status::Success {
      self.logger.success(&format!(
        "Controller: Voice recognition stopped - {}",
        result.message
      ));
    } else {
      self.logger.error(&format!(
        "Controller: Failed to stop voice recognition - {}",
        result.message
      ));
    }

    result
  }

  #[allow(non_snake_case)]
  pub async fn setVlmModeState(&self) {
    let mut voiceService = self.voiceService.lock().await;
    voiceService.setVlmModeState().await;
  }

  #[allow(non_snake_case)]
  pub async fn setVlmCaptureState(&self, windowId: Option<u32>, captureMode: CaptureMode) {
    let voiceService = self.voiceService.lock().await;
    voiceService.setVlmCaptureState(windowId, captureMode).await;
  }

  #[allow(non_snake_case)]
  pub async fn getVoiceService(&self) -> Arc<Mutex<VoiceService>> {
    Arc::clone(&self.voiceService)
  }
}
