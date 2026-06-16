use async_trait::async_trait;
use base64::Engine as _;
use reqwest::Client;
use std::fs;

use crate::helpers::debug_logger::Logger;
use crate::models::tts_config::GoogleTtsConfig;
use crate::traits::base::ProviderTrait;
use crate::traits::tts::TtsServiceTrait;

pub struct GoogleTtsService {
  client: Client,
  config: GoogleTtsConfig,
  logger: Logger,
}

impl GoogleTtsService {
  pub fn new(config: GoogleTtsConfig, logger: Logger) -> Self {
    GoogleTtsService {
      client: Client::new(),
      config,
      logger,
    }
  }

  fn create_wav_header(data_len: u32) -> Vec<u8> {
    let mut header = Vec::new();
    header.extend_from_slice(b"RIFF");
    header.extend_from_slice(&(data_len + 36_u32).to_le_bytes());
    header.extend_from_slice(b"WAVE");

    header.extend_from_slice(b"fmt ");
    header.extend_from_slice(&16_u32.to_le_bytes());
    header.extend_from_slice(&1_u16.to_le_bytes());
    header.extend_from_slice(&1_u16.to_le_bytes());
    header.extend_from_slice(&24000_u32.to_le_bytes());
    header.extend_from_slice(&(24000_u32 * 2_u32).to_le_bytes());
    header.extend_from_slice(&2_u16.to_le_bytes());
    header.extend_from_slice(&16_u16.to_le_bytes());

    header.extend_from_slice(b"data");
    header.extend_from_slice(&data_len.to_le_bytes());
    header
  }

  pub async fn text_to_speech_file(&mut self, text: &str, output_path: &str) -> Result<(), String> {
    self.logger.debug(&format!(
      "Google TTS Service: Starting text-to-speech with text length: {} characters, output: {}",
      text.len(),
      output_path
    ));

    if let Some(parent) = std::path::Path::new(output_path).parent() {
      fs::create_dir_all(parent).map_err(|e| {
        self.logger.error(&format!(
          "Google TTS Service: Failed to create output directory: {}",
          e
        ));
        format!("Failed to create output directory: {}", e)
      })?;
    }

    let model_id = "gemini-2.5-flash-preview-tts";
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
                "text": format!("{}", text)
              }
            ]
          }
        ],
        "generationConfig": {
          "responseModalities": ["audio"],
          "speechConfig": {
            "voice_config": {
              "prebuilt_voice_config": {
                "voiceName": "Kore"
              }
            }
          }
        }
    });

    self
      .logger
      .debug("Google TTS Service: Sending request to Gemini TTS API");

    let mut attempt = 0;
    let response = loop {
      attempt += 1;
      let resp = self
        .client
        .post(&api_url)
        .query(&[("key", &self.config.api_key)])
        .json(&request_body)
        .send()
        .await
        .map_err(|e| {
          self.logger.error(&format!(
            "Google TTS Service: Failed to send request to Gemini TTS: {}",
            e
          ));
          format!("Failed to send request to Gemini TTS: {}", e)
        })?;

      let status = resp.status();
      if status.is_success() {
        break resp;
      } else if status == 429 && attempt == 1 {
        let error_text = resp
          .text()
          .await
          .unwrap_or_else(|_| "Unknown error".to_string());
        if let Ok(json_error) = serde_json::from_str::<serde_json::Value>(&error_text) {
          if let Some(retry_delay) = json_error["error"]["details"]
            .as_array()
            .and_then(|details| {
              details
                .iter()
                .find(|d| d["@type"] == "type.googleapis.com/google.rpc.RetryInfo")
            })
            .and_then(|retry_info| retry_info["retryDelay"].as_str())
          {
            let delay_secs = retry_delay
              .trim_end_matches('s')
              .parse::<u64>()
              .unwrap_or(40);
            self.logger.debug(&format!(
              "Google TTS Service: Rate limited, retrying in {} seconds",
              delay_secs
            ));
            tokio::time::sleep(std::time::Duration::from_secs(delay_secs)).await;
            continue;
          }
        }

        return Err(format!(
          "Gemini TTS API returned an error: Status {} - {}",
          status, error_text
        ));
      } else {
        let error_text = resp
          .text()
          .await
          .unwrap_or_else(|_| "Unknown error".to_string());
        return Err(format!(
          "Gemini TTS API returned an error: Status {} - {}",
          status, error_text
        ));
      }
    };

    let response_text = response.text().await.map_err(|e| {
      self.logger.error(&format!(
        "Google TTS Service: Failed to read response text: {}",
        e
      ));
      format!("Failed to read response text: {}", e)
    })?;
    let json_response: serde_json::Value = serde_json::from_str(&response_text).map_err(|e| {
      self.logger.error(&format!(
        "Google TTS Service: Failed to parse JSON response: {}",
        e
      ));
      format!("Failed to parse JSON response: {}", e)
    })?;
    let audio_b64 = json_response["candidates"][0]["content"]["parts"][0]["inlineData"]["data"]
      .as_str()
      .ok_or("Missing audio data in response")?;
    let pcm_data = base64::engine::general_purpose::STANDARD
      .decode(audio_b64)
      .map_err(|e| {
        self.logger.error(&format!(
          "Google TTS Service: Failed to decode base64 audio: {}",
          e
        ));
        format!("Failed to decode base64 audio: {}", e)
      })?;

    let mut wav_data = Self::create_wav_header(pcm_data.len() as u32);
    wav_data.extend_from_slice(&pcm_data);

    fs::write(output_path, wav_data).map_err(|e| {
      self.logger.error(&format!(
        "Google TTS Service: Failed to write WAV file: {}",
        e
      ));
      format!("Failed to write WAV file: {}", e)
    })?;

    self.logger.success(&format!(
      "Google TTS Service: Successfully generated speech file at: {}",
      output_path
    ));
    Ok(())
  }
}

#[async_trait]
impl TtsServiceTrait for GoogleTtsService {
  async fn text_to_speech_file(&mut self, text: &str, output_path: &str) -> Result<(), String> {
    self.text_to_speech_file(text, output_path).await
  }
}

impl ProviderTrait for GoogleTtsService {
  fn get_provider_name(&self) -> &'static str {
    "Google TTS"
  }
}
