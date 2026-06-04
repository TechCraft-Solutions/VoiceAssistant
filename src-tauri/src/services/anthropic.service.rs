/* sys lib */
use async_trait::async_trait;
use std::collections::HashMap;

/* models */
use crate::models::ai_config::AnthropicConfig;

/* helpers */
use crate::helpers::debug_logger::Logger;
use crate::helpers::http_client::HttpClient;

/* traits */
use crate::traits::ai::AiServiceTrait;

pub struct AnthropicService {
  client: HttpClient,
  config: AnthropicConfig,
  logger: Logger,
}

#[allow(non_snake_case)]
impl AnthropicService {
  pub fn new(config: AnthropicConfig, logger: Logger) -> Self {
    AnthropicService {
      client: HttpClient::new(),
      config,
      logger,
    }
  }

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

    let mut headers = HashMap::new();
    headers.insert("x-api-key", self.config.apiKey.as_str());
    headers.insert("anthropic-version", "2023-06-01");

    self
      .logger
      .debug("Anthropic Service: Sending request to Anthropic API");

    let text = self
      .client
      .make_api_request(apiUrl, requestBody, headers, &["content", "0", "text"])
      .await?;

    self.logger.success(&format!(
      "Anthropic Service: Successfully generated text of {} characters",
      text.len()
    ));

    Ok(text)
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
