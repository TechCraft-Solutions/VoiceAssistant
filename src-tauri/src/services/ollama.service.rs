/* sys lib */
use async_trait::async_trait;
use reqwest::Client;
use serde_json::Value;

/* models */
use crate::models::ai_config::OllamaConfig;

/* traits */
use crate::traits::ai::AiServiceTrait;

pub struct OllamaService {
  client: Client,
  config: OllamaConfig,
}

impl OllamaService {
  #[allow(non_snake_case)]
  pub fn new(config: OllamaConfig) -> Self {
    OllamaService {
      client: Client::new(),
      config,
    }
  }

  #[allow(non_snake_case)]
  pub async fn getAvailableModels(&self) -> Result<Vec<String>, String> {
    let apiUrl = format!("{}/api/tags", self.config.address.trim_end_matches('/'));

    let response = self
      .client
      .get(&apiUrl)
      .send()
      .await
      .map_err(|e| format!("Failed to send request to Ollama: {}", e))?;

    if response.status().is_success() {
      let jsonResponse: Value = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse JSON response: {}", e))?;

      let models: Vec<String> = jsonResponse["models"]
        .as_array()
        .ok_or("Missing models array")?
        .iter()
        .map(|m| m["name"].as_str().unwrap_or("").to_string())
        .filter(|n| !n.is_empty())
        .collect();

      Ok(models)
    } else {
      let status = response.status();
      let errorText = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown error".to_string());
      Err(format!(
        "Ollama API returned an error: Status {} - {}",
        status, errorText
      ))
    }
  }

  #[allow(non_snake_case)]
  pub async fn generateText(&self, prompt: &str) -> Result<String, String> {
    let apiUrl = format!("{}/api/generate", self.config.address.trim_end_matches('/'));

    let requestBody = serde_json::json!({
        "model": self.config.model,
        "prompt": prompt,
        "stream": false
    });

    let response = self
      .client
      .post(&apiUrl)
      .json(&requestBody)
      .send()
      .await
      .map_err(|e| format!("Failed to send request to Ollama: {}", e))?;

    if response.status().is_success() {
      let jsonResponse: Value = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse JSON response: {}", e))?;

      let text = jsonResponse["response"]
        .as_str()
        .ok_or("Missing response text")?
        .to_string();

      Ok(text)
    } else {
      let status = response.status();
      let errorText = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown error".to_string());
      Err(format!(
        "Ollama API returned an error: Status {} - {}",
        status, errorText
      ))
    }
  }
}

#[async_trait]
impl AiServiceTrait for OllamaService {
  async fn generateText(&self, prompt: &str) -> Result<String, String> {
    self.generateText(prompt).await
  }

  fn getProviderName(&self) -> &'static str {
    "Ollama"
  }
}
