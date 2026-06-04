/* sys lib */
use async_trait::async_trait;
use std::collections::HashMap;

/* models */
use crate::models::ai_config::QwenConfig;

/* helpers */
use crate::helpers::debug_logger::Logger;
use crate::helpers::http_client::HttpClient;

/* traits */
use crate::traits::ai::AiServiceTrait;

pub struct QwenService {
  client: HttpClient,
  config: QwenConfig,
  logger: Logger,
}

#[allow(non_snake_case)]
impl QwenService {
  pub fn new(config: QwenConfig, logger: Logger) -> Self {
    QwenService {
      client: HttpClient::new(),
      config,
      logger,
    }
  }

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

    let auth_header = format!("Bearer {}", self.config.apiKey);
    let mut headers = HashMap::new();
    headers.insert("Authorization", auth_header.as_str());
    headers.insert("Content-Type", "application/json");

    self
      .logger
      .debug("Qwen Service: Sending request to Qwen API");

    let text = self
      .client
      .make_api_request(apiUrl, requestBody, headers, &["output", "text"])
      .await?;

    self.logger.success(&format!(
      "Qwen Service: Successfully generated text of {} characters",
      text.len()
    ));

    Ok(text)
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
