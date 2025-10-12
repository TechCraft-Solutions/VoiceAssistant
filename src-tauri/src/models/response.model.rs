/* sys lib */
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum Status {
  Success,
  Info,
  Warning,
  Error,
}

#[derive(Serialize, Clone)]
pub struct Response {
  pub status: Status,
  pub message: String,
  pub data: Value,
}

impl Response {
  pub fn new(status: Status, message: String, data: Value) -> Self {
    Response {
      status,
      message,
      data,
    }
  }

  pub fn success(message: String, data: Value) -> Self {
    Response::new(Status::Success, message, data)
  }

  pub fn info(message: String, data: Value) -> Self {
    Response::new(Status::Info, message, data)
  }

  pub fn warning(message: String, data: Value) -> Self {
    Response::new(Status::Warning, message, data)
  }

  pub fn error(message: String) -> Self {
    Response::new(Status::Error, message, Value::String("".to_string()))
  }
}
