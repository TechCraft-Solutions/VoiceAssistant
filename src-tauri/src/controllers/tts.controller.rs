/* sys lib */
use std::sync::Arc;
use tokio::sync::Mutex;

/* services */
use crate::services::tts::TtsService;

#[allow(non_snake_case)]
pub struct TtsController {
  pub ttsService: Arc<Mutex<TtsService>>,
}

impl TtsController {
  #[allow(non_snake_case)]
  pub fn new(ttsService: Arc<Mutex<TtsService>>) -> Self {
    Self { ttsService }
  }
}
