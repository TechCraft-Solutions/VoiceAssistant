/* sys lib */
use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

#[derive(Serialize, Clone, PartialEq, TS)]
#[serde(rename_all = "lowercase")]
#[ts(rename_all = "snake_case")]
pub enum Status {
  Success,
  Info,
  Warning,
  Error,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "snake_case")]
pub struct Response<T = Value> {
  pub status: Status,
  pub message: String,
  pub data: T,
}

impl<T> Response<T> {
  pub fn new(status: Status, message: String, data: T) -> Self {
    Response {
      status,
      message,
      data,
    }
  }

  pub fn success(message: String, data: T) -> Self {
    Response::new(Status::Success, message, data)
  }

  pub fn info(message: String, data: T) -> Self {
    Response::new(Status::Info, message, data)
  }

  pub fn warning(message: String, data: T) -> Self {
    Response::new(Status::Warning, message, data)
  }
}

impl Response<Value> {
  pub fn error(message: String) -> Self {
    Response::new(Status::Error, message, Value::Null)
  }
}
