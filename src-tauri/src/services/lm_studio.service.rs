/* sys lib */
use async_trait::async_trait;
use std::collections::HashMap;

/* models */
use crate::models::ai_config::LmStudioConfig;

/* helpers */
use crate::helpers::debug_logger::Logger;
use crate::helpers::http_client::HttpClient;

/* traits */
use crate::traits::ai::AiServiceTrait;

pub struct LmStudioService {
  client: HttpClient,
  config: LmStudioConfig,
  logger: Logger,
}

#[allow(non_snake_case)]
impl LmStudioService {
  pub fn new(config: LmStudioConfig, logger: Logger) -> Self {
    LmStudioService {
      client: HttpClient::new(),
      config,
      logger,
    }
  }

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

    let mut headers = HashMap::new();
    headers.insert("Content-Type", "application/json");

    self
      .logger
      .debug("LM Studio Service: Sending request to LM Studio API");

    let text = self
      .client
      .make_api_request(
        &apiUrl,
        requestBody,
        headers,
        &["choices", "0", "message", "content"],
      )
      .await?;

    self.logger.success(&format!(
      "LM Studio Service: Successfully generated text of {} characters",
      text.len()
    ));

    Ok(text)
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
