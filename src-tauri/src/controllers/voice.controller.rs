/* sys lib */
use std::sync::Arc;
use tokio::sync::Mutex;

/* models */
use crate::models::response::{Response, Status};

/* services */
use crate::services::voice::VoiceService;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[allow(non_snake_case)]
pub struct VoiceController {
  pub voiceService: Arc<Mutex<VoiceService>>,
  logger: Logger,
}

#[allow(non_snake_case)]
impl VoiceController {
  pub fn new(voiceService: Arc<Mutex<VoiceService>>, logger: Logger) -> Self {
    Self {
      voiceService,
      logger,
    }
  }

  pub async fn isListening(&self) -> bool {
    let service = self.voiceService.lock().await;
    service.isListening()
  }

  pub async fn startVoiceRecognition(
    &self,
    listenToAppAudio: bool,
    microphoneEnabled: bool,
  ) -> Response {
    let audioMode = if microphoneEnabled && listenToAppAudio {
      "microphone + application"
    } else if microphoneEnabled {
      "microphone only"
    } else if listenToAppAudio {
      "application only"
    } else {
      "no audio sources"
    };

    self.logger.debug(&format!(
      "Controller: Starting voice recognition with audio mode: {}",
      audioMode
    ));

    let mut service = self.voiceService.lock().await;
    let result = service
      .startRecognition(listenToAppAudio, microphoneEnabled)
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

  pub async fn getVoiceService(&self) -> Arc<Mutex<VoiceService>> {
    Arc::clone(&self.voiceService)
  }
}
