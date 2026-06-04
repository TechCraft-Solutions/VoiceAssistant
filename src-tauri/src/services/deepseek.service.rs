/* sys lib */
use async_trait::async_trait;
use std::collections::HashMap;

/* models */
use crate::models::ai_config::DeepseekConfig;

/* helpers */
use crate::helpers::debug_logger::Logger;
use crate::helpers::http_client::HttpClient;

/* traits */
use crate::traits::ai::AiServiceTrait;

pub struct DeepseekService {
  client: HttpClient,
  config: DeepseekConfig,
  logger: Logger,
}

#[allow(non_snake_case)]
impl DeepseekService {
  pub fn new(config: DeepseekConfig, logger: Logger) -> Self {
    DeepseekService {
      client: HttpClient::new(),
      config,
      logger,
    }
  }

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

    let auth_header = format!("Bearer {}", self.config.apiKey);
    let mut headers = HashMap::new();
    headers.insert("Authorization", auth_header.as_str());

    self
      .logger
      .debug("Deepseek Service: Sending request to Deepseek API");

    let text = self
      .client
      .make_api_request(
        apiUrl,
        requestBody,
        headers,
        &["choices", "0", "message", "content"],
      )
      .await?;

    self.logger.success(&format!(
      "Deepseek Service: Successfully generated text of {} characters",
      text.len()
    ));

    Ok(text)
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
