/* sys lib */
use std::sync::{Arc, Mutex};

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
  pub fn startVoiceRecognition(&self) -> crate::models::response::Response {
    let mut recognizer = self.voiceService.lock().unwrap();
    recognizer.startRecognition()
  }

  #[allow(non_snake_case)]
  pub fn stopVoiceRecognition(&self) -> crate::models::response::Response {
    let mut recognizer = self.voiceService.lock().unwrap();
    recognizer.stopRecognition()
  }
}
