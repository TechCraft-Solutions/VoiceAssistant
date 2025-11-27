/* sys lib */
use async_trait::async_trait;
use base64::{engine::general_purpose, Engine as _};
use reqwest::Client;
use serde::Deserialize;

/* traits */
use crate::traits::stt::SttServiceTrait;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[derive(Debug, Deserialize)]
struct SpeechResponse {
  results: Option<Vec<SpeechResult>>,
}

#[derive(Debug, Deserialize)]
struct Alternative {
  transcript: String,
  confidence: f32,
}

#[derive(Debug, Deserialize)]
struct SpeechResult {
  alternatives: Vec<Alternative>,
}

#[derive(Clone)]
#[allow(non_snake_case)]
pub struct GoogleSTTService {
  client: Client,
  apiKey: String,
  logger: Logger,
}

impl GoogleSTTService {
  #[allow(non_snake_case)]
  pub fn new(apiKey: String, logger: Logger) -> Self {
    GoogleSTTService {
      client: Client::new(),
      apiKey,
      logger,
    }
  }

  #[allow(non_snake_case)]
  pub async fn recognizeSpeech(
    &self,
    audio_bytes: &[i16],
    language: &str,
  ) -> Result<String, String> {
    self.logger.debug(&format!(
      "Google STT Service: Starting speech recognition with audio length: {} samples, language: {}",
      audio_bytes.len(),
      language
    ));

    let mut wavData = Vec::new();
    let channels = 1u16;
    let sampleRate = 16000u32;
    let bitsPerSample = 16u16;
    let byteRate = (sampleRate * channels as u32 * (bitsPerSample / 8) as u32) as u32;
    let blockAlign = (channels * (bitsPerSample / 8)) as u16;
    let dataSize = (audio_bytes.len() * 2) as u32;

    wavData.extend_from_slice(b"RIFF");
    wavData.extend_from_slice(&(36 + dataSize).to_le_bytes());
    wavData.extend_from_slice(b"WAVE");
    wavData.extend_from_slice(b"fmt ");
    wavData.extend_from_slice(&16u32.to_le_bytes());
    wavData.extend_from_slice(&1u16.to_le_bytes());
    wavData.extend_from_slice(&(channels as u16).to_le_bytes());
    wavData.extend_from_slice(&(sampleRate as u32).to_le_bytes());
    wavData.extend_from_slice(&byteRate.to_le_bytes());
    wavData.extend_from_slice(&blockAlign.to_le_bytes());
    wavData.extend_from_slice(&(bitsPerSample as u16).to_le_bytes());
    wavData.extend_from_slice(b"data");
    wavData.extend_from_slice(&dataSize.to_le_bytes());

    for &sample in audio_bytes {
      wavData.extend_from_slice(&sample.to_le_bytes());
    }

    let audioContent = general_purpose::STANDARD.encode(&wavData);

    let languageCode = match language {
      "English" => "en-US",
      "Russian" => "ru-RU",
      _ => "en-US",
    };

    self.logger.debug(&format!(
      "Google STT Service: Prepared WAV data with {} bytes, language code: {}",
      wavData.len(),
      languageCode
    ));

    let requestBody = serde_json::json!({
      "config": {
      "encoding": "LINEAR16",
      "sampleRateHertz": 16000,
      "languageCode": languageCode,
      "enableAutomaticPunctuation": true,
      "model": "default"
    },
    "audio": {
      "content": audioContent
    }
    });

    let url = format!(
      "https://speech.googleapis.com/v1/speech:recognize?key={}",
      self.apiKey
    );

    self
      .logger
      .debug("Google STT Service: Sending request to Google Speech API");

    let response = self
      .client
      .post(&url)
      .json(&requestBody)
      .send()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Google STT Service: Failed to send request to Google Speech API: {}",
          e
        ));
        format!("Failed to send request to Google Speech API: {}", e)
      })?;

    if response.status().is_success() {
      let jsonResponse: SpeechResponse = response.json().await.map_err(|e| {
        self.logger.error(&format!(
          "Google STT Service: Failed to parse JSON response: {}",
          e
        ));
        format!("Failed to parse JSON response: {}", e)
      })?;

      if let Some(results) = jsonResponse.results {
        if let Some(firstResult) = results.first() {
          if let Some(firstAlt) = firstResult.alternatives.first() {
            let transcript = firstAlt.transcript.clone();
            if !transcript.is_empty() {
              self.logger.success(&format!(
                "Google STT Service: Successfully recognized speech: '{}'",
                transcript
              ));
            }
            return Ok(transcript);
          }
        }
      }

      self
        .logger
        .error("Google STT Service: No transcription found in response");
      Err("No transcription found in response".to_string())
    } else {
      let status = response.status();
      let errorText = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown error".to_string());

      self.logger.error(&format!(
        "Google STT Service: Google Speech API returned an error: Status {} - {}",
        status, errorText
      ));

      Err(format!(
        "Google Speech API returned an error: Status {} - {}",
        status, errorText
      ))
    }
  }
}

#[async_trait]
impl SttServiceTrait for GoogleSTTService {
  #[allow(non_snake_case)]
  async fn recognizeSpeech(&self, audioBytes: &[i16], language: &str) -> Result<String, String> {
    self.recognizeSpeech(audioBytes, language).await
  }

  fn getProviderName(&self) -> &'static str {
    "Google STT"
  }
}
