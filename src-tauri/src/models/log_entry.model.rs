/* sys lib */
use serde::{Deserialize, Serialize};

#[allow(non_snake_case)]
#[derive(Serialize, Deserialize, Clone)]
pub struct LogEntry {
  pub level: String,
  pub message: String,
  pub timestamp: String,
  pub targetWindow: Option<String>,
}
