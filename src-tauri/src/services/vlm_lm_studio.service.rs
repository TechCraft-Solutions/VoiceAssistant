use async_trait::async_trait;
use reqwest::Client;
use serde_json::Value;

use crate::constants::DEFAULT_MAX_TOKENS;
use crate::helpers::debug_logger::Logger;
use crate::models::vlm_config::VlmLmStudioConfig;
use crate::traits::base::ProviderTrait;
use crate::traits::vlm::VlmServiceTrait;

pub struct VlmLmStudioService {
  client: Client,
  config: VlmLmStudioConfig,
  logger: Logger,
}

impl VlmLmStudioService {
  pub fn new(config: VlmLmStudioConfig, logger: Logger) -> Self {
    VlmLmStudioService {
      client: Client::new(),
      config,
      logger,
    }
  }

  async fn generate_with_image(&self, prompt: &str, image_data: &str) -> Result<String, String> {
    self.logger.debug(&format!("VLM LM Studio Service: Starting image generation with prompt length: {} characters and image data length: {} characters",
      prompt.len(), image_data.len()));

    let api_url = format!("{}/v1/chat/completions", self.config.address);

    let request_body = serde_json::json!({
      "model": "local-model",
      "messages": [
        {
          "role": "user",
          "content": [
            {
              "type": "text",
              "text": prompt
            },
            {
              "type": "image_url",
              "image_url": {
                "url": format!("data:image/png;base64,{}", image_data)
              }
            }
          ]
        }
      ],
      "temperature": 0.7,
      "max_tokens": DEFAULT_MAX_TOKENS
    });

    self
      .logger
      .debug("VLM LM Studio Service: Sending request to LM Studio VLM API");

    let response = self
      .client
      .post(&api_url)
      .json(&request_body)
      .send()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "VLM LM Studio Service: Failed to send request to LM Studio VLM: {}",
          e
        ));
        format!("Failed to send request to LM Studio VLM: {}", e)
      })?;

    if response.status().is_success() {
      let json_response: Value = response.json().await.map_err(|e| {
        self.logger.error(&format!(
          "VLM LM Studio Service: Failed to parse JSON response: {}",
          e
        ));
        format!("Failed to parse JSON response: {}", e)
      })?;

      let text = json_response["choices"][0]["message"]["content"]
        .as_str()
        .ok_or("Missing text in response")?
        .to_string();

      self.logger.success(&format!(
        "VLM LM Studio Service: Successfully generated text of {} characters",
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
        "VLM LM Studio Service: LM Studio VLM API returned an error: Status {} - {}",
        status, error_text
      ));
      Err(format!(
        "LM Studio VLM API returned an error: Status {} - {}",
        status, error_text
      ))
    }
  }
}

#[async_trait]
impl VlmServiceTrait for VlmLmStudioService {
  async fn generate_with_image(&self, prompt: &str, image_data: &str) -> Result<String, String> {
    self.generate_with_image(prompt, image_data).await
  }
}

impl ProviderTrait for VlmLmStudioService {
  fn get_provider_name(&self) -> &'static str {
    "LM Studio VLM"
  }
}
