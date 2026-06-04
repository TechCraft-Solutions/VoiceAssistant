/* sys lib */
use async_trait::async_trait;
use std::collections::HashMap;

/* models */
use crate::models::ai_config::GoogleGeminiConfig;

/* helpers */
use crate::helpers::debug_logger::Logger;
use crate::helpers::http_client::HttpClient;

/* traits */
use crate::traits::ai::AiServiceTrait;

pub struct GoogleGeminiService {
  client: HttpClient,
  config: GoogleGeminiConfig,
  logger: Logger,
}

#[allow(non_snake_case)]
impl GoogleGeminiService {
  pub fn new(config: GoogleGeminiConfig, logger: Logger) -> Self {
    GoogleGeminiService {
      client: HttpClient::new(),
      config,
      logger,
    }
  }

  pub async fn generateText(&self, prompt: &str) -> Result<String, String> {
    self.logger.debug(&format!(
      "Google Gemini Service: Starting text generation with prompt length: {} characters",
      prompt.len()
    ));

    let modelId = "gemini-2.5-flash";
    let generateContentApi = "generateContent";
    let apiUrl = format!(
      "https://generativelanguage.googleapis.com/v1beta/models/{modelId}:{generateContentApi}?key={}",
      self.config.apiKey
    );

    let requestBody = serde_json::json!({
        "contents": [
          {
            "role": "user",
            "parts": [
              {
                "text": prompt
              }
            ]
          }
        ],
        "generationConfig": {
          "temperature": 0.7,
          "maxOutputTokens": 500
        }
    });

    let mut headers = HashMap::new();
    headers.insert("Content-Type", "application/json");

    self
      .logger
      .debug("Google Gemini Service: Sending request to Gemini API");

    let text = self
      .client
      .make_api_request(
        &apiUrl,
        requestBody,
        headers,
        &["candidates", "0", "content", "parts", "0", "text"],
      )
      .await?;

    self.logger.success(&format!(
      "Google Gemini Service: Successfully generated text of {} characters",
      text.len()
    ));

    Ok(text)
  }
}

#[async_trait]
impl AiServiceTrait for GoogleGeminiService {
  async fn generateText(&self, prompt: &str) -> Result<String, String> {
    self.generateText(prompt).await
  }

  fn getProviderName(&self) -> &'static str {
    "Google Gemini"
  }
}
