/* sys lib */
use std::sync::Arc;
use tokio::sync::Mutex;

/* models */
use crate::models::response::{Response, Status};

/* services */
use crate::services::vlm_voice::{CaptureMode, VlmVoiceService};

/* helpers */
use crate::helpers::debug_logger::Logger;

pub struct VlmController {
  pub vlm_voice_service: Arc<Mutex<VlmVoiceService>>,
  logger: Logger,
}

impl VlmController {
  pub fn new(vlm_voice_service: Arc<Mutex<VlmVoiceService>>, logger: Logger) -> Self {
    Self {
      vlm_voice_service,
      logger,
    }
  }

  pub async fn start_vlm_recognition(&self) -> Response {
    self
      .logger
      .debug("Controller: Starting VLM voice recognition");

    let mut service = self.vlm_voice_service.lock().await;
    let result = service.start_recognition().await;
    if result.status == Status::Success {
      self.logger.success(&format!(
        "Controller: VLM voice recognition started - {}",
        result.message
      ));
    } else {
      self.logger.error(&format!(
        "Controller: Failed to start VLM voice recognition - {}",
        result.message
      ));
    }

    result
  }

  pub async fn stop_vlm_recognition(&self) -> Response {
    self
      .logger
      .debug("Controller: Stopping VLM voice recognition");

    let mut service = self.vlm_voice_service.lock().await;
    let result = service.stop_recognition().await;
    if result.status == Status::Success {
      self.logger.success(&format!(
        "Controller: VLM voice recognition stopped - {}",
        result.message
      ));
    } else {
      self.logger.error(&format!(
        "Controller: Failed to stop VLM voice recognition - {}",
        result.message
      ));
    }

    result
  }

  pub async fn set_vlm_capture_state(
    &self,
    window_id: Option<u32>,
    capture_mode: CaptureMode,
  ) -> Response {
    self.logger.debug(&format!(
      "Controller: Setting VLM capture state - window_id: {:?}, capture_mode: {:?}",
      window_id, capture_mode
    ));

    let service = self.vlm_voice_service.lock().await;
    service.set_vlm_capture_state(window_id, capture_mode).await;

    self
      .logger
      .success("Controller: VLM capture state set successfully");
    Response::success(
      "VLM capture state set successfully".to_string(),
      serde_json::Value::Null,
    )
  }

  pub async fn get_vlm_voice_service(&self) -> Arc<Mutex<VlmVoiceService>> {
    Arc::clone(&self.vlm_voice_service)
  }
}
