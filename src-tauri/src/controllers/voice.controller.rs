/* sys lib */
use std::sync::Arc;
use tokio::sync::Mutex;

/* models */
use crate::models::response::Response;

/* services */
use crate::services::voice::{CaptureMode, VoiceService};

#[allow(non_snake_case)]
pub struct VoiceController {
  pub voiceService: Arc<Mutex<VoiceService>>,
}

impl VoiceController {
  #[allow(non_snake_case)]
  pub fn new(voiceService: Arc<Mutex<VoiceService>>) -> Self {
    Self { voiceService }
  }

  #[allow(non_snake_case)]
  pub async fn startVoiceRecognition(&self) -> Response {
    let mut service = self.voiceService.lock().await;
    service.startRecognition().await
  }

  #[allow(non_snake_case)]
  pub async fn startVoiceRecognitionWithAudioMode(&self, listenToAppAudio: bool) -> Response {
    let mut service = self.voiceService.lock().await;
    service
      .startRecognitionWithAudioMode(listenToAppAudio)
      .await
  }

  #[allow(non_snake_case)]
  pub async fn stopVoiceRecognition(&self) -> Response {
    let mut recognizer = self.voiceService.lock().await;
    recognizer.stopRecognition().await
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
