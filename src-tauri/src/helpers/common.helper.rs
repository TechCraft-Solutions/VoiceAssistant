/* sys lib */
use tauri::{AppHandle, Emitter};

/* models */
use crate::models::response::{Response, Status};

pub struct CommonHelper;

#[allow(non_snake_case)]
impl CommonHelper {
  pub fn cleanMarkdownForTts(text: &str) -> String {
    let cleaned = text.replace("*", "");

    cleaned.trim().to_string()
  }

  pub fn emitUserError(app: &AppHandle, userMessage: &str) {
    let notification = Response::<()>::new(Status::Error, userMessage.to_string(), ());

    let _ = app.emit("ResponseNotification", notification);
  }
}
