/* sys lib */
use async_trait::async_trait;
use std::collections::HashMap;

/* models */
use crate::models::ai_config::OllamaConfig;

/* helpers */
use crate::helpers::debug_logger::Logger;
use crate::helpers::http_client::HttpClient;

/* traits */
use crate::traits::ai::AiServiceTrait;

pub struct OllamaService {
  client: HttpClient,
  config: OllamaConfig,
  logger: Logger,
}

#[allow(non_snake_case)]
impl OllamaService {
  pub fn new(config: OllamaConfig, logger: Logger) -> Self {
    OllamaService {
      client: HttpClient::new(),
      config,
      logger,
    }
  }

  pub async fn getAvailableModels(&self) -> Result<Vec<String>, String> {
    self.logger.debug(&format!(
      "Ollama Service: Getting available models from address: {}",
      self.config.address
    ));

    let apiUrl = format!("{}/api/tags", self.config.address.trim_end_matches('/'));

    let json_str = self.client.get(&apiUrl).await?;
    let jsonResponse: serde_json::Value = serde_json::from_str(&json_str)
      .map_err(|e| format!("Failed to parse JSON response: {}", e))?;

    let models: Vec<String> = jsonResponse["models"]
      .as_array()
      .ok_or("Missing models array")?
      .iter()
      .map(|m| m["name"].as_str().unwrap_or("").to_string())
      .filter(|n| !n.is_empty())
      .collect();

    self.logger.success(&format!(
      "Ollama Service: Successfully retrieved {} available models",
      models.len()
    ));

    Ok(models)
  }

  pub async fn generateText(&self, prompt: &str) -> Result<String, String> {
    self.logger.debug(&format!(
      "Ollama Service: Starting text generation with prompt length: {} characters, model: {}",
      prompt.len(),
      self.config.model
    ));

    let apiUrl = format!("{}/api/generate", self.config.address.trim_end_matches('/'));

    let requestBody = serde_json::json!({
        "model": self.config.model,
        "prompt": prompt,
        "stream": false
    });

    let mut headers = HashMap::new();
    headers.insert("Content-Type", "application/json");

    self
      .logger
      .debug("Ollama Service: Sending request to Ollama API");

    let text = self
      .client
      .make_api_request(&apiUrl, requestBody, headers, &["response"])
      .await?;

    self.logger.success(&format!(
      "Ollama Service: Successfully generated text of {} characters",
      text.len()
    ));

    Ok(text)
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
