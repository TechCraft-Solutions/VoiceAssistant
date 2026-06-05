/* sys lib */
use std::sync::Arc;
use tokio::sync::Mutex;

/* models */
use crate::models::response::{Response, Status};

/* services */
use crate::services::voice::VoiceService;

/* helpers */
use crate::helpers::debug_logger::Logger;

pub struct VoiceController {
  pub voice_service: Arc<Mutex<VoiceService>>,
  logger: Logger,
}

impl VoiceController {
  pub fn new(voice_service: Arc<Mutex<VoiceService>>, logger: Logger) -> Self {
    Self {
      voice_service,
      logger,
    }
  }

  pub async fn is_listening(&self) -> bool {
    let service = self.voice_service.lock().await;
    service.is_listening()
  }

  pub async fn start_voice_recognition(
    &self,
    listen_to_app_audio: bool,
    microphone_enabled: bool,
  ) -> Response {
    let audio_mode = if microphone_enabled && listen_to_app_audio {
      "microphone + application"
    } else if microphone_enabled {
      "microphone only"
    } else if listen_to_app_audio {
      "application only"
    } else {
      "no audio sources"
    };

    self.logger.debug(&format!(
      "Controller: Starting voice recognition with audio mode: {}",
      audio_mode
    ));

    let mut service = self.voice_service.lock().await;
    let result = service
      .start_recognition(listen_to_app_audio, microphone_enabled)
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

  pub async fn stop_voice_recognition(&self) -> Response {
    self.logger.debug("Controller: Stopping voice recognition");

    let mut recognizer = self.voice_service.lock().await;
    let result = recognizer.stop_recognition().await;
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

  pub async fn get_voice_service(&self) -> Arc<Mutex<VoiceService>> {
    Arc::clone(&self.voice_service)
  }
}
