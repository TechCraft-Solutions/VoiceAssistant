/* sys lib */
use async_trait::async_trait;
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;
use std::fs;
use tokio::process::Command;
use uuid::Uuid;

/* models */
use crate::models::tts_config::CharacterAiConfig;

/* traits */
use crate::traits::tts::TtsServiceTrait;

/* helpers */
use crate::helpers::debug_logger::Logger;

const BASE_URL: &str = "https://beta.character.ai";

#[derive(Deserialize)]
#[allow(non_snake_case)]
struct CharacterInfo {
  externalId: String,
  versionId: String,
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
struct ChatCreateResponse {
  chatId: String,
  userId: Option<String>,
}

#[derive(Deserialize)]
struct SendMessageResponse {
  history: Vec<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct Voice {
  id: String,
  name: String,
}

pub struct CharacterAiTtsService {
  client: Client,
  config: CharacterAiConfig,
  logger: Logger,
}

impl CharacterAiTtsService {
  pub fn new(config: CharacterAiConfig, logger: Logger) -> Self {
    CharacterAiTtsService {
      client: Client::new(),
      config,
      logger,
    }
  }

  #[allow(non_snake_case)]
  pub async fn textToSpeechFile(&mut self, text: &str, outputPath: &str) -> Result<(), String> {
    self.logger.debug(&format!(
      "Character AI TTS Service: Starting text-to-speech with text length: {} characters",
      text.len()
    ));

    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
      "Authorization",
      format!("Token {}", self.config.userToken)
        .parse()
        .map_err(|e| format!("Header error: {}", e))?,
    );
    headers.insert(
      "Content-Type",
      "application/json"
        .parse()
        .map_err(|e| format!("Header error: {}", e))?,
    );
    headers.insert(
      "User-Agent",
      "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36"
        .parse()
        .map_err(|e| format!("Header error: {}", e))?,
    );

    self
      .logger
      .debug("Character AI TTS Service: Fetching character info");

    let charUrl = format!(
      "{}/v1/characters/{}/info",
      BASE_URL, self.config.characterId
    );
    let charInfoRes = self
      .client
      .get(&charUrl)
      .headers(headers.clone())
      .send()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Character AI TTS Service: Failed to get character info: {}",
          e
        ));
        format!("Failed to get character info: {}", e)
      })?
      .json::<CharacterInfo>()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Character AI TTS Service: Failed to parse character info JSON: {}",
          e
        ));
        format!("JSON parse: {}", e)
      })?;
    let externalId = charInfoRes.externalId;
    let versionId = charInfoRes.versionId;

    self.logger.debug(&format!(
      "Character AI TTS Service: Creating chat for character: {}",
      self.config.characterId
    ));

    let createBody =
      json!({"characterId": self.config.characterId, "title": "Rust Voice Assistant Chat"});
    let createUrl = format!("{}/v1/chats", BASE_URL);
    let chatRes = self
      .client
      .post(&createUrl)
      .headers(headers.clone())
      .json(&createBody)
      .send()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Character AI TTS Service: Failed to create chat: {}",
          e
        ));
        format!("Create chat failed: {}", e)
      })?
      .json::<ChatCreateResponse>()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Character AI TTS Service: Failed to parse chat creation response: {}",
          e
        ));
        format!("JSON parse: {}", e)
      })?;
    let chatId = chatRes.chatId;

    let history: Vec<serde_json::Value> = vec![];
    let emptyVec: Vec<serde_json::Value> = vec![];

    let requestId = Uuid::new_v4();
    let sendBody = json!({
      "characterId": self.config.characterId,
      "characterExternalId": externalId,
      "characterVersionId": versionId,
      "chatId": chatId,
      "text": text,
      "history": history,
      "isFirstMessage": true,
      "stream": false,
      "requestId": requestId,
      "rankingMethod": "random",
      "voiceId": null
    });

    self
      .logger
      .debug("Character AI TTS Service: Sending message to character AI");

    let sendUrl = format!("{}/v1/chat/streaming", BASE_URL);
    let sendRes = self
      .client
      .post(&sendUrl)
      .headers(headers.clone())
      .json(&sendBody)
      .send()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Character AI TTS Service: Failed to send message: {}",
          e
        ));
        format!("Send message failed: {}", e)
      })?
      .json::<SendMessageResponse>()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Character AI TTS Service: Failed to parse message response: {}",
          e
        ));
        format!("JSON parse: {}", e)
      })?;

    let lastHistory = sendRes.history.last().ok_or("No history in response")?;
    let turns = lastHistory
      .get("turns")
      .and_then(|t| t.as_array())
      .unwrap_or(&emptyVec);
    if turns.is_empty() {
      self
        .logger
        .error("Character AI TTS Service: No turns in response");
      return Err("No turns in response".to_string());
    }
    let firstTurn = &turns[0];
    let candidates = firstTurn
      .get("candidates")
      .and_then(|c| c.as_array())
      .unwrap_or(&emptyVec);
    if candidates.is_empty() {
      self
        .logger
        .error("Character AI TTS Service: No candidates in response");
      return Err("No candidates in response".to_string());
    }
    let _responseText = candidates[0]["text"].as_str().unwrap_or("");
    let turnId = lastHistory["id"].as_str().unwrap_or("");
    let candidateId = candidates[0]["id"].as_str().unwrap_or("");

    self
      .logger
      .debug("Character AI TTS Service: Fetching available voices");

    let voicesUrl = format!("{}/v1/voices", BASE_URL);
    let voicesRes = self
      .client
      .get(&voicesUrl)
      .headers(headers.clone())
      .send()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Character AI TTS Service: Failed to fetch voices: {}",
          e
        ));
        format!("Get voices failed: {}", e)
      })?
      .json::<Vec<Voice>>()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Character AI TTS Service: Failed to parse voices response: {}",
          e
        ));
        format!("JSON parse: {}", e)
      })?;
    let voice = voicesRes.first().ok_or("No voices found")?;
    let voiceId = voice.id.clone();

    let ttsBody = json!({
      "chatId": chatId,
      "turnId": turnId,
      "candidateId": candidateId,
      "voiceId": voiceId
    });
    let ttsUrl = format!("{}/v1/chat/tts", BASE_URL);

    self
      .logger
      .debug("Character AI TTS Service: Generating speech from text");

    let mp3Bytes = self
      .client
      .post(&ttsUrl)
      .headers(headers)
      .json(&ttsBody)
      .send()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Character AI TTS Service: Failed to generate speech: {}",
          e
        ));
        format!("Generate speech failed: {}", e)
      })?
      .bytes()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Character AI TTS Service: Failed to retrieve speech bytes: {}",
          e
        ));
        format!("Bytes error: {}", e)
      })?;

    let tempMp3 = "/tmp/voice_assistant/character_ai_temp.mp3";
    fs::write(tempMp3, &mp3Bytes).map_err(|e| {
      self.logger.error(&format!(
        "Character AI TTS Service: Failed to write temporary MP3: {}",
        e
      ));
      format!("Write temp MP3: {}", e)
    })?;

    let cmd = format!(
      "ffmpeg -i '{}' -vn -ar 44100 -ac 2 -ab 192k -f wav '{}' && rm '{}'",
      tempMp3, outputPath, tempMp3
    );

    self
      .logger
      .debug("Character AI TTS Service: Converting MP3 to WAV using FFmpeg");

    let status = Command::new("sh")
      .arg("-c")
      .arg(cmd)
      .status()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Character AI TTS Service: FFmpeg command failed: {}",
          e
        ));
        format!("FFmpeg failed: {}", e)
      })?;
    if !status.success() {
      self
        .logger
        .error("Character AI TTS Service: FFmpeg conversion failed with non-zero exit status");
      return Err("FFmpeg conversion failed".to_string());
    }

    self.logger.success(&format!(
      "Character AI TTS Service: Successfully generated speech file at: {}",
      outputPath
    ));

    Ok(())
  }
}

#[async_trait]
impl TtsServiceTrait for CharacterAiTtsService {
  #[allow(non_snake_case)]
  async fn textToSpeechFile(&mut self, text: &str, outputPath: &str) -> Result<(), String> {
    self.textToSpeechFile(text, outputPath).await
  }

  fn getProviderName(&self) -> &'static str {
    "Character AI"
  }
}
