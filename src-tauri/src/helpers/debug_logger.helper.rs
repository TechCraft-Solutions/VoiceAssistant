/* sys lib */
use tauri::{AppHandle, Emitter};

/* models */
use crate::models::log_entry::LogEntry;

#[derive(Clone)]
pub struct Logger {
  pub app_handle: AppHandle,
}

impl Logger {
  pub fn new(app_handle: AppHandle) -> Self {
    Self { app_handle }
  }

  pub fn log(&self, level: &str, message: &str) {
    self.log_with_target(level, message);
  }

  pub fn log_with_target(&self, level: &str, message: &str) {
    let log_entry = LogEntry {
      level: level.to_string(),
      message: message.to_string(),
      timestamp: chrono::Utc::now().to_rfc3339(),
    };

    if let Err(e) = self.app_handle.emit("app-log", log_entry.clone()) {
      let _ = self.app_handle.emit(
        "app-log",
        LogEntry {
          level: "ERROR".to_string(),
          message: format!("Failed to emit log event to all windows: {}", e),
          timestamp: chrono::Utc::now().to_rfc3339(),
        },
      );
    }
  }

  pub fn debug(&self, message: &str) {
    self.log("DEBUG", message);
  }

  pub fn info(&self, message: &str) {
    self.log("INFO", message);
  }

  pub fn warn(&self, message: &str) {
    self.log("WARN", message);
  }

  pub fn error(&self, message: &str) {
    self.log("ERROR", message);
  }

  pub fn success(&self, message: &str) {
    self.log("SUCCESS", message);
  }
}
