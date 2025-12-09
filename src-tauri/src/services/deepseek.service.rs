/* sys lib */
use async_trait::async_trait;
use reqwest::Client;
use serde_json::Value;

/* models */
use crate::models::ai_config::DeepseekConfig;

/* traits */
use crate::traits::ai::AiServiceTrait;

/* helpers */
use crate::helpers::debug_logger::Logger;

pub struct DeepseekService {
  client: Client,
  config: DeepseekConfig,
  logger: Logger,
}

impl DeepseekService {
  #[allow(non_snake_case)]
  pub fn new(config: DeepseekConfig, logger: Logger) -> Self {
    DeepseekService {
      client: Client::new(),
      config,
      logger,
    }
  }

  #[allow(non_snake_case)]
  pub async fn generateText(&self, prompt: &str) -> Result<String, String> {
    self.logger.debug(&format!(
      "Deepseek Service: Starting text generation with prompt length: {} characters",
      prompt.len()
    ));

    let apiUrl = "https://api.deepseek.com/v1/chat/completions";

    let requestBody = serde_json::json!({
        "model": "deepseek-chat",
        "messages": [
          {
            "role": "user",
            "content": prompt
          }
        ],
        "temperature": 0.7,
        "max_tokens": 500
    });

    self
      .logger
      .debug("Deepseek Service: Sending request to Deepseek API");

    let response = self
      .client
      .post(apiUrl)
      .header("Authorization", format!("Bearer {}", self.config.apiKey))
      .json(&requestBody)
      .send()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Deepseek Service: Failed to send request to Deepseek: {}",
          e
        ));
        format!("Failed to send request to Deepseek: {}", e)
      })?;

    if response.status().is_success() {
      let jsonResponse: Value = response.json().await.map_err(|e| {
        self.logger.error(&format!(
          "Deepseek Service: Failed to parse JSON response: {}",
          e
        ));
        format!("Failed to parse JSON response: {}", e)
      })?;

      let text = jsonResponse["choices"][0]["message"]["content"]
        .as_str()
        .ok_or("Missing text in response")?
        .to_string();

      self.logger.success(&format!(
        "Deepseek Service: Successfully generated text of {} characters",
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
        "Deepseek Service: Deepseek API returned an error: Status {} - {}",
        status, errorText
      ));

      Err(format!(
        "Deepseek API returned an error: Status {} - {}",
        status, errorText
      ))
    }
  }
}

#[async_trait]
impl AiServiceTrait for DeepseekService {
  async fn generateText(&self, prompt: &str) -> Result<String, String> {
    self.generateText(prompt).await
  }

  fn getProviderName(&self) -> &'static str {
    "Deepseek"
  }
}
