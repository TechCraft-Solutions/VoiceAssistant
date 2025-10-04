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
    let apiUrl = "https://texttospeech.googleapis.com/v1/text:synthesize";

    let requestBody = serde_json::json!({
        "input": {
          "text": text
        },
        "voice": {
          "languageCode": "en-US",
          "name": "en-US-Wavenet-D"
        },
        "audioConfig": {
          "audioEncoding": "MP3"
        }
    });

    let response = self
      .client
      .post(apiUrl)
      .query(&[("key", &self.config.apiKey)])
      .json(&requestBody)
      .send()
      .await
      .map_err(|e| format!("Failed to send request to Google TTS: {}", e))?;

    if response.status().is_success() {
      let jsonResponse: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse Google TTS response: {}", e))?;
      let audioContent = jsonResponse["audioContent"]
        .as_str()
        .ok_or("Missing audioContent in Google TTS response")?;
      let audioData = general_purpose::STANDARD
        .decode(audioContent)
        .map_err(|e| format!("Failed to decode base64 audio: {}", e))?;
      Ok(audioData)
    } else {
      let status = response.status();
      let errorText = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown error".to_string());
      Err(format!(
        "Google TTS API returned an error: Status {} - {}",
        status, errorText
      ))
    }
  }
}
