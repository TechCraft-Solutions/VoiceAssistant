/* sys lib */
use std::io::Write;
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager};

/* models */
use crate::models::log_entry::LogEntry;

#[derive(Clone)]
pub struct Logger {
  pub app_handle: AppHandle,
}

impl Logger {
  const MAX_LOG_SIZE: u64 = 5 * 1024 * 1024;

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

  fn get_log_dir(&self) -> Option<PathBuf> {
    self
      .app_handle
      .path()
      .app_data_dir()
      .ok()
      .map(|p| p.join("logs"))
  }

  pub fn log_to_file(&self, level: &str, message: &str, data: Option<&str>) {
    if let Some(log_dir) = self.get_log_dir() {
      let log_file = log_dir.join("app.log");

      if let Ok(meta) = std::fs::metadata(&log_file) {
        if meta.len() > Self::MAX_LOG_SIZE {
          let _ = std::fs::rename(&log_file, log_dir.join("app.log.old"));
        }
      }

      let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
      let line = format!(
        "[{}] {} - {}{}\n",
        timestamp,
        level.to_uppercase(),
        message,
        data.map(|d| format!(" | {}", d)).unwrap_or_default()
      );

      let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_file)
        .and_then(|mut f| f.write_all(line.as_bytes()));
    }
  }
}
