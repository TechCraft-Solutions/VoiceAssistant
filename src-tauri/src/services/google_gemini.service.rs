/* sys lib */
use async_trait::async_trait;
use reqwest::Client;
use serde_json::Value;

/* models */
use crate::models::ai_config::GoogleGeminiConfig;

/* traits */
use crate::traits::ai::AiServiceTrait;

/* helpers */
use crate::helpers::debug_logger::Logger;

pub struct GoogleGeminiService {
  client: Client,
  config: GoogleGeminiConfig,
  logger: Logger,
}

impl GoogleGeminiService {
  #[allow(non_snake_case)]
  pub fn new(config: GoogleGeminiConfig, logger: Logger) -> Self {
    GoogleGeminiService {
      client: Client::new(),
      config,
      logger,
    }
  }

  #[allow(non_snake_case)]
  pub async fn generateText(&self, prompt: &str) -> Result<String, String> {
    self.logger.debug(&format!(
      "Google Gemini Service: Starting text generation with prompt length: {} characters",
      prompt.len()
    ));

    let modelId = "gemini-2.5-flash";
    let generateContentApi = "generateContent";
    let apiUrl = format!(
      "https://generativelanguage.googleapis.com/v1beta/models/{modelId}:{generateContentApi}"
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

    self
      .logger
      .debug("Google Gemini Service: Sending request to Gemini API");

    let response = self
      .client
      .post(&apiUrl)
      .query(&[("key", &self.config.apiKey)])
      .json(&requestBody)
      .send()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Google Gemini Service: Failed to send request to Gemini: {}",
          e
        ));
        format!("Failed to send request to Gemini: {}", e)
      })?;

    if response.status().is_success() {
      let jsonResponse: Value = response.json().await.map_err(|e| {
        self.logger.error(&format!(
          "Google Gemini Service: Failed to parse JSON response: {}",
          e
        ));
        format!("Failed to parse JSON response: {}", e)
      })?;

      let text = jsonResponse["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .ok_or("Missing text in response")?
        .to_string();

      self.logger.success(&format!(
        "Google Gemini Service: Successfully generated text of {} characters",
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
        "Google Gemini Service: Gemini API returned an error: Status {} - {}",
        status, errorText
      ));

      Err(format!(
        "Gemini API returned an error: Status {} - {}",
        status, errorText
      ))
    }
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
