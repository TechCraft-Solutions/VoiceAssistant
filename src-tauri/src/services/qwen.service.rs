/* sys lib */
use async_trait::async_trait;
use reqwest::Client;
use serde_json::Value;

/* models */
use crate::models::ai_config::QwenConfig;

/* traits */
use crate::traits::ai::AiServiceTrait;

/* helpers */
use crate::helpers::debug_logger::Logger;

pub struct QwenService {
  client: Client,
  config: QwenConfig,
  logger: Logger,
}

impl QwenService {
  #[allow(non_snake_case)]
  pub fn new(config: QwenConfig, logger: Logger) -> Self {
    QwenService {
      client: Client::new(),
      config,
      logger,
    }
  }

  #[allow(non_snake_case)]
  pub async fn generateText(&self, prompt: &str) -> Result<String, String> {
    self.logger.debug(&format!(
      "Qwen Service: Starting text generation with prompt length: {} characters",
      prompt.len()
    ));

    let apiUrl = "https://dashscope.aliyuncs.com/api/v1/services/aigc/text-generation/generation";

    let requestBody = serde_json::json!({
        "model": "qwen-turbo",
        "input": {
          "messages": [
            {
              "role": "user",
              "content": prompt
            }
          ]
        },
        "parameters": {
          "temperature": 0.7,
          "max_tokens": 500
        }
    });

    self
      .logger
      .debug("Qwen Service: Sending request to Qwen API");

    let response = self
      .client
      .post(apiUrl)
      .header("Authorization", format!("Bearer {}", self.config.apiKey))
      .header("Content-Type", "application/json")
      .json(&requestBody)
      .send()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Qwen Service: Failed to send request to Qwen: {}",
          e
        ));
        format!("Failed to send request to Qwen: {}", e)
      })?;

    if response.status().is_success() {
      let jsonResponse: Value = response.json().await.map_err(|e| {
        self.logger.error(&format!(
          "Qwen Service: Failed to parse JSON response: {}",
          e
        ));
        format!("Failed to parse JSON response: {}", e)
      })?;

      let text = jsonResponse["output"]["text"]
        .as_str()
        .ok_or("Missing text in response")?
        .to_string();

      self.logger.success(&format!(
        "Qwen Service: Successfully generated text of {} characters",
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
        "Qwen Service: Qwen API returned an error: Status {} - {}",
        status, errorText
      ));

      Err(format!(
        "Qwen API returned an error: Status {} - {}",
        status, errorText
      ))
    }
  }
}

#[async_trait]
impl AiServiceTrait for QwenService {
  async fn generateText(&self, prompt: &str) -> Result<String, String> {
    self.generateText(prompt).await
  }

  fn getProviderName(&self) -> &'static str {
    "Qwen"
  }
}
