use std::sync::Arc;

#[derive(Clone)]
pub struct Logger;

impl Logger {
  pub fn new() -> Self {
    Self
  }

  pub fn debug(&self, _msg: &str) {}
  pub fn info(&self, _msg: &str) {}
  pub fn warn(&self, _msg: &str) {}
  pub fn error(&self, _msg: &str) {}
  pub fn success(&self, _msg: &str) {}
}

impl Default for Logger {
  fn default() -> Self {
    Self::new()
  }
}
