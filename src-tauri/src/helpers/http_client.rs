use reqwest::Client;
use serde_json::Value;
use std::collections::HashMap;

use crate::helpers::debug_logger::Logger;

#[derive(Clone)]
pub struct HttpClient {
  client: Client,
  logger: Logger,
}

impl HttpClient {
  pub fn new(logger: Logger) -> Self {
    Self {
      client: Client::new(),
      logger,
    }
  }

  pub async fn get(&self, url: &str) -> Result<String, String> {
    self
      .logger
      .debug(&format!("HttpClient: GET request to {}", url));
    let response = self.client.get(url).send().await.map_err(|e| {
      self
        .logger
        .error(&format!("HttpClient: Request failed: {}", e));
      format!("Request failed: {}", e)
    })?;

    if response.status().is_success() {
      let json: Value = response.json().await.map_err(|e| {
        self
          .logger
          .error(&format!("HttpClient: Parse failed: {}", e));
        format!("Parse failed: {}", e)
      })?;
      self
        .logger
        .debug(&format!("HttpClient: GET request successful"));
      Ok(json.to_string())
    } else {
      let status = response.status();
      let error_text = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown".to_string());
      self.logger.warn(&format!(
        "HttpClient: API returned {} - {}",
        status, error_text
      ));
      Err(format!("API returned {} - {}", status, error_text))
    }
  }

  pub async fn make_api_request(
    &self,
    url: &str,
    body: Value,
    headers: HashMap<&str, String>,
    response_json_path: &[&str],
  ) -> Result<String, String> {
    self
      .logger
      .debug(&format!("HttpClient: POST request to {}", url));
    let mut request = self.client.post(url);
    for (key, value) in headers {
      request = request.header(key, &value[..]);
    }

    let response = request.json(&body).send().await.map_err(|e| {
      self
        .logger
        .error(&format!("HttpClient: Request failed: {}", e));
      format!("Request failed: {}", e)
    })?;

    if response.status().is_success() {
      let json: Value = response.json().await.map_err(|e| {
        self
          .logger
          .error(&format!("HttpClient: Parse failed: {}", e));
        format!("Parse failed: {}", e)
      })?;
      let text = response_json_path
        .iter()
        .try_fold(&json, |acc, key| acc.get(*key))
        .ok_or("Missing path in response")?
        .as_str()
        .ok_or("Text not found at path")?
        .to_string();
      self
        .logger
        .debug(&format!("HttpClient: POST request successful"));
      Ok(text)
    } else {
      let status = response.status();
      let error_text = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown".to_string());
      self.logger.warn(&format!(
        "HttpClient: API returned {} - {}",
        status, error_text
      ));
      Err(format!("API returned {} - {}", status, error_text))
    }
  }
}
