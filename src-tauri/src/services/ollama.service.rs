/* sys lib */
use async_trait::async_trait;
use reqwest::Client;
use serde_json::Value;

/* models */
use crate::models::ai_config::OllamaConfig;

/* traits */
use crate::traits::ai::AiServiceTrait;

/* helpers */
use crate::helpers::debug_logger::Logger;

pub struct OllamaService {
  client: Client,
  config: OllamaConfig,
  logger: Option<Logger>,
}

impl OllamaService {
  #[allow(non_snake_case)]
  pub fn new(config: OllamaConfig) -> Self {
    OllamaService {
      client: Client::new(),
      config,
      logger: None,
    }
  }

  #[allow(non_snake_case)]
  pub fn setLogger(&mut self, logger: Logger) {
    self.logger = Some(logger);
  }

  #[allow(non_snake_case)]
  pub async fn getAvailableModels(&self) -> Result<Vec<String>, String> {
    if let Some(ref logger) = self.logger {
      logger.debug(&format!(
        "Ollama Service: Getting available models from address: {}",
        self.config.address
      ));
    }

    let apiUrl = format!("{}/api/tags", self.config.address.trim_end_matches('/'));

    let response = self.client.get(&apiUrl).send().await.map_err(|e| {
      if let Some(ref logger) = self.logger {
        logger.error(&format!(
          "Ollama Service: Failed to send request to Ollama: {}",
          e
        ));
      }
      format!("Failed to send request to Ollama: {}", e)
    })?;

    if response.status().is_success() {
      let jsonResponse: Value = response.json().await.map_err(|e| {
        if let Some(ref logger) = self.logger {
          logger.error(&format!(
            "Ollama Service: Failed to parse JSON response: {}",
            e
          ));
        }
        format!("Failed to parse JSON response: {}", e)
      })?;

      let models: Vec<String> = jsonResponse["models"]
        .as_array()
        .ok_or("Missing models array")?
        .iter()
        .map(|m| m["name"].as_str().unwrap_or("").to_string())
        .filter(|n| !n.is_empty())
        .collect();

      if let Some(ref logger) = self.logger {
        logger.success(&format!(
          "Ollama Service: Successfully retrieved {} available models",
          models.len()
        ));
      }

      Ok(models)
    } else {
      let status = response.status();
      let errorText = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown error".to_string());

      if let Some(ref logger) = self.logger {
        logger.error(&format!(
          "Ollama Service: API returned an error: Status {} - {}",
          status, errorText
        ));
      }
      Err(format!(
        "Ollama API returned an error: Status {} - {}",
        status, errorText
      ))
    }
  }

  #[allow(non_snake_case)]
  pub async fn generateText(&self, prompt: &str) -> Result<String, String> {
    if let Some(ref logger) = self.logger {
      logger.debug(&format!(
        "Ollama Service: Starting text generation with prompt length: {} characters, model: {}",
        prompt.len(),
        self.config.model
      ));
    }

    let apiUrl = format!("{}/api/generate", self.config.address.trim_end_matches('/'));

    let requestBody = serde_json::json!({
        "model": self.config.model,
        "prompt": prompt,
        "stream": false
    });

    if let Some(ref logger) = self.logger {
      logger.debug("Ollama Service: Sending request to Ollama API");
    }

    let response = self
      .client
      .post(&apiUrl)
      .json(&requestBody)
      .send()
      .await
      .map_err(|e| {
        if let Some(ref logger) = self.logger {
          logger.error(&format!(
            "Ollama Service: Failed to send request to Ollama: {}",
            e
          ));
        }
        format!("Failed to send request to Ollama: {}", e)
      })?;

    if response.status().is_success() {
      let jsonResponse: Value = response.json().await.map_err(|e| {
        if let Some(ref logger) = self.logger {
          logger.error(&format!(
            "Ollama Service: Failed to parse JSON response: {}",
            e
          ));
        }
        format!("Failed to parse JSON response: {}", e)
      })?;

      let text = jsonResponse["response"]
        .as_str()
        .ok_or("Missing response text")?
        .to_string();

      if let Some(ref logger) = self.logger {
        logger.success(&format!(
          "Ollama Service: Successfully generated text of {} characters",
          text.len()
        ));
      }

      Ok(text)
    } else {
      let status = response.status();
      let errorText = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown error".to_string());

      if let Some(ref logger) = self.logger {
        logger.error(&format!(
          "Ollama Service: API returned an error: Status {} - {}",
          status, errorText
        ));
      }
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
