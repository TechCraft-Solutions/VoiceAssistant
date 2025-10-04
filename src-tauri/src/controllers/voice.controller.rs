/* models */
use crate::models::response::Response;

/* services */
use crate::services::voice_recognizer::VoiceRecognizer;

pub struct VoiceController {
  recognizer: VoiceRecognizer,
}

impl VoiceController {
  #[allow(non_snake_case)]
  pub fn new(recognizer: VoiceRecognizer) -> Self {
    VoiceController { recognizer }
  }

  #[allow(non_snake_case)]
  pub fn startVoiceRecognition(&mut self) -> Response {
    match self.recognizer.startRecognition() {
      Ok(response) => response,
      Err(e) => Response::error(format!("Failed to start voice recognition: {}", e)),
    }
  }

  #[allow(non_snake_case)]
  pub fn stopVoiceRecognition(&mut self) -> Response {
    println!("Backend: stopVoiceRecognition method called.");
    match self.recognizer.stopRecognition() {
      Ok(response) => response,
      Err(e) => Response::error(format!("Failed to stop voice recognition: {}", e)),
    }
  }
}
