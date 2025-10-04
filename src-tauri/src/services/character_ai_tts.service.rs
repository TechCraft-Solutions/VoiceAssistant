/* sys lib */
use reqwest::Client;

/* models */
use crate::models::tts_config::CharacterAiConfig;

pub struct CharacterAiTtsService {
  client: Client,
  config: CharacterAiConfig,
}

impl CharacterAiTtsService {
  #[allow(non_snake_case)]
  pub fn new(config: CharacterAiConfig) -> Self {
    CharacterAiTtsService {
      client: Client::new(),
      config,
    }
  }

  #[allow(non_snake_case)]
  pub async fn textToSpeech(&self, text: &str) -> Result<Vec<u8>, String> {
    let apiUrl = "https://api.characteraivoice.com/generate";

    let requestBody = serde_json::json!({
        "text": text,
        "character": self.config.characterId,
        "emotion": "neutral",
    });

    let response = self
      .client
      .post(apiUrl)
      .header("Authorization", format!("Bearer {}", self.config.userId))
      .json(&requestBody)
      .send()
      .await
      .map_err(|e| format!("Failed to send request to Character AI: {}", e))?;

    if response.status().is_success() {
      let audioData = response
        .bytes()
        .await
        .map_err(|e| format!("Failed to get audio data from response: {}", e))?;
      Ok(audioData.to_vec())
    } else {
      let status = response.status();
      let errorText = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown error".to_string());
      Err(format!(
        "Character AI TTS API returned an error: Status {} - {}",
        status, errorText
      ))
    }
  }
}
