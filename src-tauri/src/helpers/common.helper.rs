/* sys lib */
use tauri::{AppHandle, Emitter};

/* logger */
use crate::helpers::debug_logger::Logger;

/* models */
use crate::models::response::{Response, Status};

#[derive(Clone)]
pub struct CommonHelper {
  logger: Logger,
}

impl CommonHelper {
  pub fn new(logger: Logger) -> Self {
    logger.debug("CommonHelper: Initializing");
    Self { logger }
  }

  pub fn clean_markdown_for_tts(&self, text: &str) -> String {
    self.logger.debug("CommonHelper: Cleaning markdown for TTS");
    let cleaned = text.replace("*", "");
    self
      .logger
      .debug("CommonHelper: Markdown cleaned successfully");
    cleaned.trim().to_string()
  }

  pub fn emit_user_error(&self, app: &AppHandle, user_message: &str) {
    self.logger.warn(&format!(
      "CommonHelper: Emitting user error: {}",
      user_message
    ));
    let notification = Response::<()>::new(Status::Error, user_message.to_string(), ());
    let _ = app.emit("ResponseNotification", notification);
  }
}
