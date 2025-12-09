/* sys lib */
use async_trait::async_trait;
use reqwest::Client;
use serde_json::Value;

/* models */
use crate::models::ai_config::AnthropicConfig;

/* traits */
use crate::traits::ai::AiServiceTrait;

/* helpers */
use crate::helpers::debug_logger::Logger;

pub struct AnthropicService {
  client: Client,
  config: AnthropicConfig,
  logger: Logger,
}

impl AnthropicService {
  #[allow(non_snake_case)]
  pub fn new(config: AnthropicConfig, logger: Logger) -> Self {
    AnthropicService {
      client: Client::new(),
      config,
      logger,
    }
  }

  #[allow(non_snake_case)]
  pub async fn generateText(&self, prompt: &str) -> Result<String, String> {
    self.logger.debug(&format!(
      "Anthropic Service: Starting text generation with prompt length: {} characters",
      prompt.len()
    ));

    let apiUrl = "https://api.anthropic.com/v1/messages";

    let requestBody = serde_json::json!({
        "model": "claude-3-haiku-20240307",
        "max_tokens": 500,
        "temperature": 0.7,
        "messages": [
          {
            "role": "user",
            "content": prompt
          }
        ]
    });

    self
      .logger
      .debug("Anthropic Service: Sending request to Anthropic API");

    let response = self
      .client
      .post(apiUrl)
      .header("x-api-key", &self.config.apiKey)
      .header("anthropic-version", "2023-06-01")
      .json(&requestBody)
      .send()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Anthropic Service: Failed to send request to Anthropic: {}",
          e
        ));
        format!("Failed to send request to Anthropic: {}", e)
      })?;

    if response.status().is_success() {
      let jsonResponse: Value = response.json().await.map_err(|e| {
        self.logger.error(&format!(
          "Anthropic Service: Failed to parse JSON response: {}",
          e
        ));
        format!("Failed to parse JSON response: {}", e)
      })?;

      let text = jsonResponse["content"][0]["text"]
        .as_str()
        .ok_or("Missing text in response")?
        .to_string();

      self.logger.success(&format!(
        "Anthropic Service: Successfully generated text of {} characters",
        text.len()
      ));

      Ok(text)
    } else {
      let status = response.status();
      let errorText = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown error".to_string());

      self.logger.error(&format!(
        "Anthropic Service: Anthropic API returned an error: Status {} - {}",
        status, errorText
      ));

      Err(format!(
        "Anthropic API returned an error: Status {} - {}",
        status, errorText
      ))
    }
  }
}

#[async_trait]
impl AiServiceTrait for AnthropicService {
  async fn generateText(&self, prompt: &str) -> Result<String, String> {
    self.generateText(prompt).await
  }

  fn getProviderName(&self) -> &'static str {
    "Anthropic"
  }
}
