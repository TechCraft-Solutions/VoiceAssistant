/* sys lib */
use async_trait::async_trait;
use reqwest::Client;
use serde_json::Value;

/* models */
use crate::models::vlm_config::VlmGoogleGeminiConfig;

/* traits */
use crate::traits::vlm::VlmServiceTrait;

/* helpers */
use crate::helpers::debug_logger::Logger;

pub struct VlmGoogleGeminiService {
  client: Client,
  config: VlmGoogleGeminiConfig,
  logger: Option<Logger>,
}

impl VlmGoogleGeminiService {
  #[allow(non_snake_case)]
  pub fn new(config: VlmGoogleGeminiConfig) -> Self {
    VlmGoogleGeminiService {
      client: Client::new(),
      config,
      logger: None,
    }
  }

  #[allow(non_snake_case)]
  pub fn setLogger(&mut self, logger: Logger) {
    self.logger = Some(logger);
  }

  #[allow(non_snake_case)]
  async fn generateWithImage(&self, prompt: &str, image_data: &str) -> Result<String, String> {
    if let Some(ref logger) = self.logger {
      logger.debug(&format!("VLM Google Gemini Service: Starting image generation with prompt length: {} characters and image data length: {} characters",
        prompt.len(), image_data.len()));
    }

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
        "maxOutputTokens": 500
      }
    });

    if let Some(ref logger) = self.logger {
      logger.debug("VLM Google Gemini Service: Sending request to Gemini VLM API");
    }

    let response = self
      .client
      .post(&apiUrl)
      .query(&[("key", &self.config.apiKey)])
      .json(&requestBody)
      .send()
      .await
      .map_err(|e| {
        if let Some(ref logger) = self.logger {
          logger.error(&format!(
            "VLM Google Gemini Service: Failed to send request to Gemini VLM: {}",
            e
          ));
        }
        format!("Failed to send request to Gemini VLM: {}", e)
      })?;

    if response.status().is_success() {
      let jsonResponse: Value = response.json().await.map_err(|e| {
        if let Some(ref logger) = self.logger {
          logger.error(&format!(
            "VLM Google Gemini Service: Failed to parse JSON response: {}",
            e
          ));
        }
        format!("Failed to parse JSON response: {}", e)
      })?;

      let text = jsonResponse["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .ok_or("Missing text in response")?
        .to_string();

      if let Some(ref logger) = self.logger {
        logger.success(&format!(
          "VLM Google Gemini Service: Successfully generated text of {} characters",
          text.len()
        ));
      }

      Ok(text)
    } else {
      let status = response.status();
      let errorText = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown error".to_string());

      if let Some(ref logger) = self.logger {
        logger.error(&format!(
          "VLM Google Gemini Service: Gemini VLM API returned an error: Status {} - {}",
          status, errorText
        ));
      }
      Err(format!(
        "Gemini VLM API returned an error: Status {} - {}",
        status, errorText
      ))
    }
  }
}

#[async_trait]
impl VlmServiceTrait for VlmGoogleGeminiService {
  async fn generateWithImage(&self, prompt: &str, image_data: &str) -> Result<String, String> {
    self.generateWithImage(prompt, image_data).await
  }

  fn getProviderName(&self) -> &'static str {
    "Google Gemini VLM"
  }
}
