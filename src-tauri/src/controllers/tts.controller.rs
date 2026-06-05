/* sys lib */
use std::sync::Arc;
use tokio::sync::Mutex;

/* services */
use crate::services::tts::TtsService;

pub struct TtsController {
  pub ttsService: Arc<Mutex<TtsService>>,
}

impl TtsController {
  pub fn new(ttsService: Arc<Mutex<TtsService>>) -> Self {
    Self { ttsService }
  }
}
