/* sys lib */
use std::sync::Arc;
use tokio::sync::Mutex;

/* models */
use crate::models::response::Response;

/* services */
use crate::services::voice::VoiceService;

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
    let mut recognizer = self.voiceService.lock().await;
    recognizer.startRecognition().await
  }

  #[allow(non_snake_case)]
  pub async fn startVoiceRecognitionWithAudioMode(&self, listenToAppAudio: bool) -> Response {
    let mut recognizer = self.voiceService.lock().await;
    recognizer
      .startRecognitionWithAudioMode(listenToAppAudio)
      .await
  }

  #[allow(non_snake_case)]
  pub async fn stopVoiceRecognition(&self) -> Response {
    let mut recognizer = self.voiceService.lock().await;
    recognizer.stopRecognition().await
  }
}
