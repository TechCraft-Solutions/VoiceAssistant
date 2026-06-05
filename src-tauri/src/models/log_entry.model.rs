/* sys lib */
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub struct LogEntry {
  pub level: String,
  pub message: String,
  pub timestamp: String,
}
