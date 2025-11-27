/* sys lib */
use std::sync::Arc;
use tokio::sync::Mutex;

/* services */
use crate::services::tts::TtsService;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[allow(non_snake_case)]
pub struct TtsController {
  pub ttsService: Arc<Mutex<TtsService>>,
  logger: Logger,
}

impl TtsController {
  #[allow(non_snake_case)]
  pub fn new(ttsService: Arc<Mutex<TtsService>>, logger: Logger) -> Self {
    Self {
      ttsService,
      logger,
    }
  }
}
