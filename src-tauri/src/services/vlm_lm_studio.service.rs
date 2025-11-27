/* sys lib */
use async_trait::async_trait;
use reqwest::Client;
use serde_json::Value;

/* models */
use crate::models::vlm_config::VlmLmStudioConfig;

/* traits */
use crate::traits::vlm::VlmServiceTrait;

/* helpers */
use crate::helpers::debug_logger::Logger;

pub struct VlmLmStudioService {
  client: Client,
  config: VlmLmStudioConfig,
  logger: Option<Logger>,
}

impl VlmLmStudioService {
  #[allow(non_snake_case)]
  pub fn new(config: VlmLmStudioConfig) -> Self {
    VlmLmStudioService {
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
      logger.debug(&format!("VLM LM Studio Service: Starting image generation with prompt length: {} characters and image data length: {} characters",
        prompt.len(), image_data.len()));
    }

    let apiUrl = format!("{}/v1/chat/completions", self.config.address);

    let requestBody = serde_json::json!({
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
      "max_tokens": 500
    });

    if let Some(ref logger) = self.logger {
      logger.debug("VLM LM Studio Service: Sending request to LM Studio VLM API");
    }

    let response = self
      .client
      .post(&apiUrl)
      .json(&requestBody)
      .send()
      .await
      .map_err(|e| {
        if let Some(ref logger) = self.logger {
          logger.error(&format!(
            "VLM LM Studio Service: Failed to send request to LM Studio VLM: {}",
            e
          ));
        }
        format!("Failed to send request to LM Studio VLM: {}", e)
      })?;

    if response.status().is_success() {
      let jsonResponse: Value = response.json().await.map_err(|e| {
        if let Some(ref logger) = self.logger {
          logger.error(&format!(
            "VLM LM Studio Service: Failed to parse JSON response: {}",
            e
          ));
        }
        format!("Failed to parse JSON response: {}", e)
      })?;

      let text = jsonResponse["choices"][0]["message"]["content"]
        .as_str()
        .ok_or("Missing text in response")?
        .to_string();

      if let Some(ref logger) = self.logger {
        logger.success(&format!(
          "VLM LM Studio Service: Successfully generated text of {} characters",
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
          "VLM LM Studio Service: LM Studio VLM API returned an error: Status {} - {}",
          status, errorText
        ));
      }
      Err(format!(
        "LM Studio VLM API returned an error: Status {} - {}",
        status, errorText
      ))
    }
  }
}

#[async_trait]
impl VlmServiceTrait for VlmLmStudioService {
  async fn generateWithImage(&self, prompt: &str, image_data: &str) -> Result<String, String> {
    self.generateWithImage(prompt, image_data).await
  }

  fn getProviderName(&self) -> &'static str {
    "LM Studio VLM"
  }
}
