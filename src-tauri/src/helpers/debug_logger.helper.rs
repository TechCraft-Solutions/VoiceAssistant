/* sys lib */
use tauri::{AppHandle, Emitter};

/* models */
use crate::models::log_entry::LogEntry;

#[derive(Clone)]
#[allow(non_snake_case)]
pub struct Logger {
  pub appHandle: AppHandle,
}

#[allow(non_snake_case)]
impl Logger {
  pub fn new(appHandle: AppHandle) -> Self {
    Self { appHandle }
  }

  pub fn log(&self, level: &str, message: &str) {
    self.logWithTarget(level, message);
  }

  pub fn logWithTarget(&self, level: &str, message: &str) {
    let logEntry = LogEntry {
      level: level.to_string(),
      message: message.to_string(),
      timestamp: chrono::Utc::now().to_rfc3339(),
    };

    if let Err(e) = self.appHandle.emit("app-log", logEntry.clone()) {
      let _ = self.appHandle.emit(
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
