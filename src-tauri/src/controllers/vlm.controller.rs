/* sys lib */
use std::sync::Arc;
use tokio::sync::Mutex;

/* models */
use crate::models::response::{Response, Status};

/* services */
use crate::services::vlm_voice::{CaptureMode, VlmVoiceService};

/* helpers */
use crate::helpers::debug_logger::Logger;

#[allow(non_snake_case)]
pub struct VlmController {
  pub vlmVoiceService: Arc<Mutex<VlmVoiceService>>,
  logger: Logger,
}

#[allow(non_snake_case)]
impl VlmController {
  pub fn new(vlmVoiceService: Arc<Mutex<VlmVoiceService>>, logger: Logger) -> Self {
    Self {
      vlmVoiceService,
      logger,
    }
  }

  pub async fn startVlmRecognition(&self) -> Response {
    self
      .logger
      .debug("Controller: Starting VLM voice recognition");

    let mut service = self.vlmVoiceService.lock().await;
    let result = service.startRecognition().await;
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

  pub async fn stopVlmRecognition(&self) -> Response {
    self
      .logger
      .debug("Controller: Stopping VLM voice recognition");

    let mut service = self.vlmVoiceService.lock().await;
    let result = service.stopRecognition().await;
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

  pub async fn setVlmCaptureState(
    &self,
    windowId: Option<u32>,
    captureMode: CaptureMode,
  ) -> Response {
    self.logger.debug(&format!(
      "Controller: Setting VLM capture state - windowId: {:?}, captureMode: {:?}",
      windowId, captureMode
    ));

    let service = self.vlmVoiceService.lock().await;
    service.setVlmCaptureState(windowId, captureMode).await;

    self
      .logger
      .success("Controller: VLM capture state set successfully");
    Response::success(
      "VLM capture state set successfully".to_string(),
      serde_json::Value::Null,
    )
  }

  pub async fn getVlmVoiceService(&self) -> Arc<Mutex<VlmVoiceService>> {
    Arc::clone(&self.vlmVoiceService)
  }
}
