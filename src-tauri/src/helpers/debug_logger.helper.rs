use std::env;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;

use log::{debug, error, info, warn};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

/* models */
use crate::models::log_entry::LogEntry;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EnhancedLogEntry {
  pub level: String,
  pub category: String,
  pub message: String,
  pub timestamp: String,
  pub context: Option<String>,
  pub operation_id: Option<String>,
  pub data: Option<String>,
}

#[derive(Clone)]
pub struct Logger {
  pub app_handle: Arc<AppHandle>,
}

impl Logger {
  #[allow(dead_code)]
  const MAX_LOG_SIZE: u64 = 5 * 1024 * 1024;

  pub fn new(app_handle: AppHandle) -> Self {
    if let Ok(profile) = env::var("PROFILE") {
      let env_file = format!(".env.{}", profile);
      dotenv::from_filename(env_file).ok();
    } else {
      dotenv::dotenv().ok();
    }
    Self {
      app_handle: Arc::new(app_handle),
    }
  }

  fn is_enabled(&self) -> bool {
    if let Ok(enabled) = env::var("LOGGING_ENABLED") {
      if enabled.to_lowercase() == "false" {
        return false;
      }
    }
    true
  }

  fn is_level_enabled(level: &str) -> bool {
    let env_key = format!("LOG_{}", level.to_uppercase());
    match env::var(&env_key) {
      Ok(val) => val.to_lowercase() != "false",
      Err(_) => true,
    }
  }

  fn should_log(&self, level: &str) -> bool {
    if !self.is_enabled() {
      return false;
    }
    Self::is_level_enabled(level)
  }

  pub fn is_all_disabled(&self) -> bool {
    !self.is_enabled()
  }

  pub fn log(&self, level: &str, message: &str) {
    self.log_with_target(level, message);
  }

  pub fn log_with_target(&self, level: &str, message: &str) {
    if !self.should_log(level) {
      return;
    }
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

    match level {
      "DEBUG" => debug!("{}", message),
      "INFO" => info!("{}", message),
      "WARN" => warn!("{}", message),
      "ERROR" => error!("{}", message),
      "SUCCESS" => info!("✓ {}", message),
      _ => info!("{}", message),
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

  pub fn log_operation(
    &self,
    operation_id: &str,
    operation: &str,
    context: &str,
    level: &str,
    message: &str,
    data: Option<&str>,
  ) {
    if !self.should_log(level) {
      return;
    }
    let log_entry = EnhancedLogEntry {
      level: level.to_string(),
      category: context.to_string(),
      message: format!("[{}] {}", operation, message),
      timestamp: chrono::Utc::now().to_rfc3339(),
      context: Some(context.to_string()),
      operation_id: Some(operation_id.to_string()),
      data: data.map(|s| s.to_string()),
    };

    if let Err(e) = self.app_handle.emit("app-log", log_entry.clone()) {
      error!("Failed to emit log: {}", e);
    }

    self.log_to_file_internal(level, context, message, data);
  }

  pub fn log_entry(&self, entry: EnhancedLogEntry) -> Result<(), String> {
    if !self.should_log(&entry.level) {
      return Ok(());
    }
    if let Err(e) = self.app_handle.emit("app-log", entry.clone()) {
      error!("Failed to emit log: {}", e);
    }

    let line = format!(
      "[{}] [{}] [{}] {} | op={} | data={}\n",
      entry.timestamp,
      entry.level.to_uppercase(),
      entry.category,
      entry.message,
      entry.operation_id.unwrap_or_default(),
      entry.data.unwrap_or_default()
    );

    if let Some(log_dir) = self.get_log_dir() {
      let log_file = log_dir.join(format!("{}.log", chrono::Local::now().format("%Y-%m-%d")));
      std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_file)
        .map_err(|e| format!("Failed to open log file: {}", e))?
        .write_all(line.as_bytes())
        .map_err(|e| format!("Failed to write log: {}", e))?;
    }

    Ok(())
  }

  pub fn get_log_dir(&self) -> Option<PathBuf> {
    self
      .app_handle
      .path()
      .app_data_dir()
      .ok()
      .map(|p| p.join("logs"))
  }

  pub fn log_to_file(&self, level: &str, message: &str, data: Option<&str>) {
    self.log_to_file_internal(level, "system", message, data);
  }

  fn log_to_file_internal(&self, level: &str, category: &str, message: &str, data: Option<&str>) {
    if !self.should_log(level) {
      return;
    }
    if let Some(log_dir) = self.get_log_dir() {
      let log_file = log_dir.join(format!("{}.log", chrono::Local::now().format("%Y-%m-%d")));

      let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
      let line = format!(
        "[{}] [{}] [{}] {} | data={}\n",
        timestamp,
        level.to_uppercase(),
        category,
        message,
        data.unwrap_or("-")
      );

      let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_file)
        .and_then(|mut f| f.write_all(line.as_bytes()));
    }
  }
}
