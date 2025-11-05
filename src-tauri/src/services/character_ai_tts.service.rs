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
}

impl CharacterAiTtsService {
  pub fn new(config: CharacterAiConfig) -> Self {
    CharacterAiTtsService {
      client: Client::new(),
      config,
    }
  }

  #[allow(non_snake_case)]
  pub async fn textToSpeechFile(&mut self, text: &str, outputPath: &str) -> Result<(), String> {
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
      .map_err(|e| format!("Failed to get character info: {}", e))?
      .json::<CharacterInfo>()
      .await
      .map_err(|e| format!("JSON parse: {}", e))?;
    let externalId = charInfoRes.externalId;
    let versionId = charInfoRes.versionId;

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
      .map_err(|e| format!("Create chat failed: {}", e))?
      .json::<ChatCreateResponse>()
      .await
      .map_err(|e| format!("JSON parse: {}", e))?;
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
    let sendUrl = format!("{}/v1/chat/streaming", BASE_URL);
    let sendRes = self
      .client
      .post(&sendUrl)
      .headers(headers.clone())
      .json(&sendBody)
      .send()
      .await
      .map_err(|e| format!("Send message failed: {}", e))?
      .json::<SendMessageResponse>()
      .await
      .map_err(|e| format!("JSON parse: {}", e))?;

    let lastHistory = sendRes.history.last().ok_or("No history in response")?;
    let turns = lastHistory
      .get("turns")
      .and_then(|t| t.as_array())
      .unwrap_or(&emptyVec);
    if turns.is_empty() {
      return Err("No turns in response".to_string());
    }
    let firstTurn = &turns[0];
    let candidates = firstTurn
      .get("candidates")
      .and_then(|c| c.as_array())
      .unwrap_or(&emptyVec);
    if candidates.is_empty() {
      return Err("No candidates in response".to_string());
    }
    let _responseText = candidates[0]["text"].as_str().unwrap_or("");
    let turnId = lastHistory["id"].as_str().unwrap_or("");
    let candidateId = candidates[0]["id"].as_str().unwrap_or("");

    let voicesUrl = format!("{}/v1/voices", BASE_URL);
    let voicesRes = self
      .client
      .get(&voicesUrl)
      .headers(headers.clone())
      .send()
      .await
      .map_err(|e| format!("Get voices failed: {}", e))?
      .json::<Vec<Voice>>()
      .await
      .map_err(|e| format!("JSON parse: {}", e))?;
    let voice = voicesRes.first().ok_or("No voices found")?;
    let voiceId = voice.id.clone();

    let ttsBody = json!({
      "chatId": chatId,
      "turnId": turnId,
      "candidateId": candidateId,
      "voiceId": voiceId
    });
    let ttsUrl = format!("{}/v1/chat/tts", BASE_URL);
    let mp3Bytes = self
      .client
      .post(&ttsUrl)
      .headers(headers)
      .json(&ttsBody)
      .send()
      .await
      .map_err(|e| format!("Generate speech failed: {}", e))?
      .bytes()
      .await
      .map_err(|e| format!("Bytes error: {}", e))?;

    let tempMp3 = "/tmp/voice_assistant/character_ai_temp.mp3";
    fs::write(tempMp3, &mp3Bytes).map_err(|e| format!("Write temp MP3: {}", e))?;

    let cmd = format!(
      "ffmpeg -i '{}' -vn -ar 44100 -ac 2 -ab 192k -f wav '{}' && rm '{}'",
      tempMp3, outputPath, tempMp3
    );
    let status = Command::new("sh")
      .arg("-c")
      .arg(cmd)
      .status()
      .await
      .map_err(|e| format!("FFmpeg failed: {}", e))?;
    if !status.success() {
      return Err("FFmpeg conversion failed".to_string());
    }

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
