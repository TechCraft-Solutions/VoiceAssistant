use async_trait::async_trait;
use base64::{engine::general_purpose, Engine as _};
use reqwest::Client;
use serde::Deserialize;

use crate::constants::SAMPLE_RATE;
use crate::helpers::debug_logger::Logger;
use crate::traits::stt::SttServiceTrait;

#[derive(Debug, Deserialize)]
struct SpeechResponse {
  results: Option<Vec<SpeechResult>>,
}

#[derive(Debug, Deserialize)]
struct Alternative {
  transcript: String,
  #[serde(default)]
  #[allow(dead_code)]
  confidence: f32,
}

#[derive(Debug, Deserialize)]
struct SpeechResult {
  alternatives: Vec<Alternative>,
}

#[derive(Clone)]
pub struct GoogleSTTService {
  client: Client,
  api_key: String,
  logger: Logger,
}

impl GoogleSTTService {
  pub fn new(api_key: String, logger: Logger) -> Self {
    GoogleSTTService {
      client: Client::new(),
      api_key,
      logger,
    }
  }

  pub async fn recognize_speech(
    &self,
    audio_bytes: &[i16],
    language: &str,
  ) -> Result<String, String> {
    self.logger.debug(&format!(
      "Google STT Service: Starting speech recognition with audio length: {} samples, language: {}",
      audio_bytes.len(),
      language
    ));

    let mut wav_data = Vec::new();
    let channels = 1u16;
    let sample_rate = SAMPLE_RATE;
    let bits_per_sample = 16u16;
    let byte_rate = sample_rate * channels as u32 * (bits_per_sample / 8) as u32;
    let block_align = channels * (bits_per_sample / 8);
    let data_size = (audio_bytes.len() * 2) as u32;

    wav_data.extend_from_slice(b"RIFF");
    wav_data.extend_from_slice(&(36 + data_size).to_le_bytes());
    wav_data.extend_from_slice(b"WAVE");
    wav_data.extend_from_slice(b"fmt ");
    wav_data.extend_from_slice(&16u32.to_le_bytes());
    wav_data.extend_from_slice(&1u16.to_le_bytes());
    wav_data.extend_from_slice(&channels.to_le_bytes());
    wav_data.extend_from_slice(&sample_rate.to_le_bytes());
    wav_data.extend_from_slice(&byte_rate.to_le_bytes());
    wav_data.extend_from_slice(&block_align.to_le_bytes());
    wav_data.extend_from_slice(&bits_per_sample.to_le_bytes());
    wav_data.extend_from_slice(b"data");
    wav_data.extend_from_slice(&data_size.to_le_bytes());

    for &sample in audio_bytes {
      wav_data.extend_from_slice(&sample.to_le_bytes());
    }

    let audio_content = general_purpose::STANDARD.encode(&wav_data);

    let language_code = match language {
      "English" => "en-US",
      "Russian" => "ru-RU",
      _ => "en-US",
    };

    self.logger.debug(&format!(
      "Google STT Service: Prepared WAV data with {} bytes, language code: {}",
      wav_data.len(),
      language_code
    ));

    let request_body = serde_json::json!({
      "config": {
      "encoding": "LINEAR16",
      "sampleRateHertz": SAMPLE_RATE,
      "languageCode": language_code,
      "enableAutomaticPunctuation": true,
      "model": "default"
    },
    "audio": {
      "content": audio_content
    }
    });

    let url = format!(
      "https://speech.googleapis.com/v1/speech:recognize?key={}",
      self.api_key
    );

    self
      .logger
      .debug("Google STT Service: Sending request to Google Speech API");

    let response = self
      .client
      .post(&url)
      .json(&request_body)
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
      let json_response: SpeechResponse = response.json().await.map_err(|e| {
        self.logger.error(&format!(
          "Google STT Service: Failed to parse JSON response: {}",
          e
        ));
        format!("Failed to parse JSON response: {}", e)
      })?;

      if let Some(results) = json_response.results {
        if let Some(first_result) = results.first() {
          if let Some(first_alt) = first_result.alternatives.first() {
            let transcript = first_alt.transcript.clone();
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
      let error_text = response
        .text()
        .await
        .unwrap_or_else(|_| "Unknown error".to_string());

      self.logger.error(&format!(
        "Google STT Service: Google Speech API returned an error: Status {} - {}",
        status, error_text
      ));

      Err(format!(
        "Google Speech API returned an error: Status {} - {}",
        status, error_text
      ))
    }
  }
}

#[async_trait]
impl SttServiceTrait for GoogleSTTService {
  async fn recognize_speech(&self, audio_bytes: &[i16], language: &str) -> Result<String, String> {
    self.recognize_speech(audio_bytes, language).await
  }
}

impl crate::traits::base::ProviderTrait for GoogleSTTService {
  fn get_provider_name(&self) -> &'static str {
    "Google STT"
  }
}
