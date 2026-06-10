use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
  #[error("Cache error: {0}")]
  Cache(String),

  #[error("Lock error: {0}")]
  Lock(String),

  #[error("Serialization error: {0}")]
  Serialization(#[from] serde_json::Error),

  #[error("IO error: {0}")]
  Io(#[from] std::io::Error),

  #[error("Command error: {0}")]
  Command(String),

  #[error("Voice error: {0}")]
  Voice(String),

  #[error("Settings error: {0}")]
  Settings(String),

  #[error("VLM error: {0}")]
  Vlm(String),

  #[error("Music error: {0}")]
  Music(String),

  #[error("HTTP error: {0}")]
  Http(String),

  #[error("Unknown error: {0}")]
  Unknown(String),
}

impl From<String> for AppError {
  fn from(s: String) -> Self {
    AppError::Unknown(s)
  }
}

impl From<&str> for AppError {
  fn from(s: &str) -> Self {
    AppError::Unknown(s.to_string())
  }
}

impl From<AppError> for String {
  fn from(err: AppError) -> Self {
    err.to_string()
  }
}

impl From<AppError> for Vec<String> {
  fn from(err: AppError) -> Self {
    vec![err.to_string()]
  }
}

use std::sync::{Arc, Mutex, MutexGuard};

pub trait MutexResult<T> {
  fn lock_result(&self) -> Result<MutexGuard<'_, T>, AppError>;
}

impl<T> MutexResult<T> for Arc<Mutex<T>> {
  fn lock_result(&self) -> Result<MutexGuard<'_, T>, AppError> {
    self
      .lock()
      .map_err(|_| AppError::Lock("mutex lock failed".into()))
  }
}

impl<T> MutexResult<T> for Mutex<T> {
  fn lock_result(&self) -> Result<MutexGuard<'_, T>, AppError> {
    self
      .lock()
      .map_err(|_| AppError::Lock("mutex lock failed".into()))
  }
}
