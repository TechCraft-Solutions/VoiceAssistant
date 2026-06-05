use reqwest::Client;
use serde_json::Value;
use std::collections::HashMap;

pub struct HttpClient {
  client: Client,
}

impl HttpClient {
  pub fn new() -> Self {
    Self {
      client: Client::new(),
    }
  }

  pub async fn get(&self, url: &str) -> Result<String, String> {
    let response = self
      .client
      .get(url)
      .send()
      .await
      .map_err(|e| format!("Request failed: {}", e))?;

    if response.status().is_success() {
      let json: Value = response
        .json()
        .await
        .map_err(|e| format!("Parse failed: {}", e))?;
      Ok(json.to_string())
    } else {
      let status = response.status();
      let error_text = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown".to_string());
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
    let mut request = self.client.post(url);
    for (key, value) in headers {
      request = request.header(&key[..], &value[..]);
    }

    let response = request
      .json(&body)
      .send()
      .await
      .map_err(|e| format!("Request failed: {}", e))?;

    if response.status().is_success() {
      let json: Value = response
        .json()
        .await
        .map_err(|e| format!("Parse failed: {}", e))?;
      let text = response_json_path
        .iter()
        .try_fold(&json, |acc, key| acc.get(*key))
        .ok_or("Missing path in response")?
        .as_str()
        .ok_or("Text not found at path")?
        .to_string();
      Ok(text)
    } else {
      let status = response.status();
      let error_text = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown".to_string());
      Err(format!("API returned {} - {}", status, error_text))
    }
  }
}

impl Default for HttpClient {
  fn default() -> Self {
    Self::new()
  }
}
