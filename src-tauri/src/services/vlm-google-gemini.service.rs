use async_trait::async_trait;
use reqwest::Client;
use serde_json::Value;

use crate::constants::DEFAULT_MAX_TOKENS;
use crate::helpers::debug_logger::Logger;
use crate::models::vlm_config::VlmGoogleGeminiConfig;
use crate::traits::base::ProviderTrait;
use crate::traits::vlm::VlmServiceTrait;

pub struct VlmGoogleGeminiService {
  client: Client,
  config: VlmGoogleGeminiConfig,
  logger: Logger,
}

impl VlmGoogleGeminiService {
  pub fn new(config: VlmGoogleGeminiConfig, logger: Logger) -> Self {
    VlmGoogleGeminiService {
      client: Client::new(),
      config,
      logger,
    }
  }

  async fn generate_with_image(&self, prompt: &str, image_data: &str) -> Result<String, String> {
    self.logger.debug(&format!("VLM Google Gemini Service: Starting image generation with prompt length: {} characters and image data length: {} characters",
      prompt.len(), image_data.len()));

    let model_id = "gemini-2.5-flash";
    let generate_content_api = "generateContent";
    let api_url = format!(
      "https://generativelanguage.googleapis.com/v1beta/models/{model_id}:{generate_content_api}"
    );

    let request_body = serde_json::json!({
      "contents": [
        {
          "role": "user",
          "parts": [
            {
              "text": prompt
            },
            {
              "inlineData": {
                "mimeType": "image/png",
                "data": image_data
              }
            }
          ]
        }
      ],
      "generationConfig": {
        "temperature": 0.7,
        "maxOutputTokens": DEFAULT_MAX_TOKENS
      }
    });

    self
      .logger
      .debug("VLM Google Gemini Service: Sending request to Gemini VLM API");

    let response = self
      .client
      .post(&api_url)
      .query(&[("key", &self.config.api_key)])
      .json(&request_body)
      .send()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "VLM Google Gemini Service: Failed to send request to Gemini VLM: {}",
          e
        ));
        format!("Failed to send request to Gemini VLM: {}", e)
      })?;

    if response.status().is_success() {
      let json_response: Value = response.json().await.map_err(|e| {
        self.logger.error(&format!(
          "VLM Google Gemini Service: Failed to parse JSON response: {}",
          e
        ));
        format!("Failed to parse JSON response: {}", e)
      })?;

      let text = json_response["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .ok_or("Missing text in response")?
        .to_string();

      self.logger.success(&format!(
        "VLM Google Gemini Service: Successfully generated text of {} characters",
        text.len()
      ));

      Ok(text)
    } else {
      let status = response.status();
      let error_text = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown error".to_string());

      self.logger.error(&format!(
        "VLM Google Gemini Service: Gemini VLM API returned an error: Status {} - {}",
        status, error_text
      ));
      Err(format!(
        "Gemini VLM API returned an error: Status {} - {}",
        status, error_text
      ))
    }
  }
}

#[async_trait]
impl VlmServiceTrait for VlmGoogleGeminiService {
  async fn generate_with_image(&self, prompt: &str, image_data: &str) -> Result<String, String> {
    self.generate_with_image(prompt, image_data).await
  }
}

impl ProviderTrait for VlmGoogleGeminiService {
  fn get_provider_name(&self) -> &'static str {
    "Google Gemini VLM"
  }
}
