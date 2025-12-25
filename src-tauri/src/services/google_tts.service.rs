/* sys lib */
use async_trait::async_trait;
use base64::Engine as _;
use reqwest::Client;
use std::fs;

/* models */
use crate::models::tts_config::GoogleTtsConfig;

/* traits */
use crate::traits::tts::TtsServiceTrait;

/* helpers */
use crate::helpers::debug_logger::Logger;

pub struct GoogleTtsService {
  client: Client,
  config: GoogleTtsConfig,
  logger: Logger,
}

impl GoogleTtsService {
  #[allow(non_snake_case)]
  pub fn new(config: GoogleTtsConfig, logger: Logger) -> Self {
    GoogleTtsService {
      client: Client::new(),
      config,
      logger,
    }
  }

  #[allow(non_snake_case)]
  fn createWavHeader(dataLen: u32) -> Vec<u8> {
    let mut header = Vec::new();
    header.extend_from_slice(b"RIFF");
    header.extend_from_slice(&(dataLen + 36_u32).to_le_bytes());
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
    header.extend_from_slice(&dataLen.to_le_bytes());
    header
  }

  #[allow(non_snake_case)]
  pub async fn textToSpeechFile(&mut self, text: &str, outputPath: &str) -> Result<(), String> {
    self.logger.debug(&format!(
      "Google TTS Service: Starting text-to-speech with text length: {} characters, output: {}",
      text.len(),
      outputPath
    ));

    if let Some(parent) = std::path::Path::new(outputPath).parent() {
      fs::create_dir_all(parent).map_err(|e| {
        self.logger.error(&format!(
          "Google TTS Service: Failed to create output directory: {}",
          e
        ));
        format!("Failed to create output directory: {}", e)
      })?;
    }

    let modelId = "gemini-2.5-flash-preview-tts";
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
                "text": format!("{}", text)
              }
            ]
          }
        ],
        "generationConfig": {
          "responseModalities": ["audio"],
          "speech_config": {
            "voice_config": {
              "prebuilt_voice_config": {
                "voice_name": "Kore"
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
        .post(&apiUrl)
        .query(&[("key", &self.config.apiKey)])
        .json(&requestBody)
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
        let errorText = resp
          .text()
          .await
          .unwrap_or_else(|_| "Unknown error".to_string());
        if let Ok(jsonError) = serde_json::from_str::<serde_json::Value>(&errorText) {
          if let Some(retryDelay) = jsonError["error"]["details"]
            .as_array()
            .and_then(|details| {
              details
                .iter()
                .find(|d| d["@type"] == "type.googleapis.com/google.rpc.RetryInfo")
            })
            .and_then(|retry_info| retry_info["retryDelay"].as_str())
          {
            let delaySecs = retryDelay
              .trim_end_matches('s')
              .parse::<u64>()
              .unwrap_or(40);
            self.logger.debug(&format!(
              "Google TTS Service: Rate limited, retrying in {} seconds",
              delaySecs
            ));
            tokio::time::sleep(std::time::Duration::from_secs(delaySecs)).await;
            continue;
          }
        }

        return Err(format!(
          "Gemini TTS API returned an error: Status {} - {}",
          status, errorText
        ));
      } else {
        let errorText = resp
          .text()
          .await
          .unwrap_or_else(|_| "Unknown error".to_string());
        return Err(format!(
          "Gemini TTS API returned an error: Status {} - {}",
          status, errorText
        ));
      }
    };

    let responseText = response.text().await.map_err(|e| {
      self.logger.error(&format!(
        "Google TTS Service: Failed to read response text: {}",
        e
      ));
      format!("Failed to read response text: {}", e)
    })?;
    let jsonResponse: serde_json::Value = serde_json::from_str(&responseText).map_err(|e| {
      self.logger.error(&format!(
        "Google TTS Service: Failed to parse JSON response: {}",
        e
      ));
      format!("Failed to parse JSON response: {}", e)
    })?;
    let audioB64 = jsonResponse["candidates"][0]["content"]["parts"][0]["inlineData"]["data"]
      .as_str()
      .ok_or("Missing audio data in response")?;
    let pcmData = base64::engine::general_purpose::STANDARD
      .decode(audioB64)
      .map_err(|e| {
        self.logger.error(&format!(
          "Google TTS Service: Failed to decode base64 audio: {}",
          e
        ));
        format!("Failed to decode base64 audio: {}", e)
      })?;

    let mut wavData = Self::createWavHeader(pcmData.len() as u32);
    wavData.extend_from_slice(&pcmData);

    fs::write(outputPath, wavData).map_err(|e| {
      self.logger.error(&format!(
        "Google TTS Service: Failed to write WAV file: {}",
        e
      ));
      format!("Failed to write WAV file: {}", e)
    })?;

    self.logger.success(&format!(
      "Google TTS Service: Successfully generated speech file at: {}",
      outputPath
    ));
    Ok(())
  }
}

#[async_trait]
impl TtsServiceTrait for GoogleTtsService {
  #[allow(non_snake_case)]
  async fn textToSpeechFile(&mut self, text: &str, outputPath: &str) -> Result<(), String> {
    self.textToSpeechFile(text, outputPath).await
  }

  fn getProviderName(&self) -> &'static str {
    "Google TTS"
  }
}
