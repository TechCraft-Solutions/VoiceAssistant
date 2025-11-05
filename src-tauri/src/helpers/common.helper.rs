/* sys lib */
use tauri::{AppHandle, Emitter};

/* models */
use crate::models::response::{Response, Status};

pub struct CommonHelper;

impl CommonHelper {
  #[allow(non_snake_case)]
  pub fn cleanMarkdownForTts(text: &str) -> String {
    let cleaned = text.replace("*", "");

    cleaned.trim().to_string()
  }

  #[allow(non_snake_case)]
  pub fn emitUserError(app: &AppHandle, userMessage: &str) {
    let notification = Response::<()>::new(Status::Error, userMessage.to_string(), ());

    let _ = app.emit("ResponseNotification", notification);
  }
}
