/* sys lib */
use async_trait::async_trait;
use reqwest::Client;
use serde_json::Value;

/* models */
use crate::models::ai_config::LmStudioConfig;

/* traits */
use crate::traits::ai::AiServiceTrait;

/* helpers */
use crate::helpers::debug_logger::Logger;

pub struct LmStudioService {
  client: Client,
  config: LmStudioConfig,
  logger: Logger,
}

impl LmStudioService {
  #[allow(non_snake_case)]
  pub fn new(config: LmStudioConfig, logger: Logger) -> Self {
    LmStudioService {
      client: Client::new(),
      config,
      logger,
    }
  }

  #[allow(non_snake_case)]
  pub async fn generateText(&self, prompt: &str) -> Result<String, String> {
    self.logger.debug(&format!(
      "LM Studio Service: Starting text generation with prompt length: {} characters, address: {}",
      prompt.len(),
      self.config.address
    ));

    let apiUrl = format!(
      "{}/v1/chat/completions",
      self.config.address.trim_end_matches('/')
    );

    let requestBody = serde_json::json!({
        "model": "local-model",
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
      .debug("LM Studio Service: Sending request to LM Studio API");

    let response = self
      .client
      .post(&apiUrl)
      .json(&requestBody)
      .send()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "LM Studio Service: Failed to send request to LM Studio: {}",
          e
        ));
        format!("Failed to send request to LM Studio: {}", e)
      })?;

    if response.status().is_success() {
      let jsonResponse: Value = response.json().await.map_err(|e| {
        self.logger.error(&format!(
          "LM Studio Service: Failed to parse JSON response: {}",
          e
        ));
        format!("Failed to parse JSON response: {}", e)
      })?;

      let text = jsonResponse["choices"][0]["message"]["content"]
        .as_str()
        .ok_or("Missing text in response")?
        .to_string();

      self.logger.success(&format!(
        "LM Studio Service: Successfully generated text of {} characters",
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
        "LM Studio Service: LM Studio API returned an error: Status {} - {}",
        status, errorText
      ));
      Err(format!(
        "LM Studio API returned an error: Status {} - {}",
        status, errorText
      ))
    }
  }
}

#[async_trait]
impl AiServiceTrait for LmStudioService {
  async fn generateText(&self, prompt: &str) -> Result<String, String> {
    self.generateText(prompt).await
  }

  fn getProviderName(&self) -> &'static str {
    "LM Studio"
  }
}
