/* sys lib */
use tauri::{AppHandle, Emitter};

/* models */
use crate::models::response::{Response, Status};

pub struct CommonHelper;

impl CommonHelper {
  pub fn clean_markdown_for_tts(text: &str) -> String {
    let cleaned = text.replace("*", "");

    cleaned.trim().to_string()
  }

  pub fn emit_user_error(app: &AppHandle, user_message: &str) {
    let notification = Response::<()>::new(Status::Error, user_message.to_string(), ());

    let _ = app.emit("ResponseNotification", notification);
  }
}
