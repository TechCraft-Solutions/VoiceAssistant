/* sys lib */
use serde::{Deserialize, Serialize};

#[allow(non_snake_case)]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LogEntry {
  pub level: String,
  pub message: String,
  pub timestamp: String,
}
