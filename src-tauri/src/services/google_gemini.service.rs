/* sys lib */
use async_trait::async_trait;
use reqwest::Client;
use serde_json::Value;

/* models */
use crate::models::ai_config::GoogleGeminiConfig;

/* traits */
use crate::traits::ai::AiServiceTrait;

pub struct GoogleGeminiService {
  client: Client,
  config: GoogleGeminiConfig,
}

impl GoogleGeminiService {
  #[allow(non_snake_case)]
  pub fn new(config: GoogleGeminiConfig) -> Self {
    GoogleGeminiService {
      client: Client::new(),
      config,
    }
  }

  #[allow(non_snake_case)]
  pub async fn generateText(&self, prompt: &str) -> Result<String, String> {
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

    let response = self
      .client
      .post(&apiUrl)
      .query(&[("key", &self.config.apiKey)])
      .json(&requestBody)
      .send()
      .await
      .map_err(|e| format!("Failed to send request to Gemini: {}", e))?;

    if response.status().is_success() {
      let jsonResponse: Value = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse JSON response: {}", e))?;

      let text = jsonResponse["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .ok_or("Missing text in response")?
        .to_string();

      Ok(text)
    } else {
      let status = response.status();
      let errorText = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown error".to_string());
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
