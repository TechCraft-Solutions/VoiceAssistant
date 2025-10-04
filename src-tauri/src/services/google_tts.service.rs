/* sys lib */
use base64::{engine::general_purpose, Engine as _};
use reqwest::Client;

/* models */
use crate::models::tts_config::GoogleTtsConfig;

pub struct GoogleTtsService {
  client: Client,
  config: GoogleTtsConfig,
}

impl GoogleTtsService {
  #[allow(non_snake_case)]
  pub fn new(config: GoogleTtsConfig) -> Self {
    GoogleTtsService {
      client: Client::new(),
      config,
    }
  }

  #[allow(non_snake_case)]
  pub async fn textToSpeech(&self, text: &str) -> Result<Vec<u8>, String> {
    let modelId = "gemini-2.5-flash-preview-tts";
    let generateContentApi = "streamGenerateContent";
    let apiUrl = format!(
      "https://generativelanguage.googleapis.com/v1beta/models/{modelId}:{generateContentApi}"
    );

    let requestBody = serde_json::json!({
        "contents": [
          {
            "role": "user",
            "parts": [
              {
                "text": text
              }
            ]
          }
        ],
        "generationConfig": {
          "responseModalities": ["audio"],
          "temperature": 1,
          "speech_config": {
            "voice_config": {
              "prebuilt_voice_config": {
                "voice_name": "Zephyr"
              }
            }
          }
        }
    });

    let response = self
      .client
      .post(&apiUrl)
      .query(&[("key", &self.config.apiKey)])
      .json(&requestBody)
      .send()
      .await
      .map_err(|e| format!("Failed to send request to Gemini TTS: {}", e))?;

    if response.status().is_success() {
      let responseText = response
        .text()
        .await
        .map_err(|e| format!("Failed to read response text: {}", e))?;
      if let Some(firstLine) = responseText.split('\n').find(|l| !l.trim().is_empty()) {
        let jsonResponse: serde_json::Value = serde_json::from_str(firstLine)
          .map_err(|e| format!("Failed to parse JSON response: {}", e))?;
        let audioB64 = jsonResponse["candidates"][0]["content"]["parts"][0]["inlineData"]["data"]
          .as_str()
          .ok_or("Missing audio data in response")?;
        let audioData = base64::engine::general_purpose::STANDARD
          .decode(audioB64)
          .map_err(|e| format!("Failed to decode base64 audio: {}", e))?;
        Ok(audioData)
      } else {
        Err("No JSON in response".to_string())
      }
    } else {
      let status = response.status();
      let errorText = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown error".to_string());
      Err(format!(
        "Gemini TTS API returned an error: Status {} - {}",
        status, errorText
      ))
    }
  }
}
