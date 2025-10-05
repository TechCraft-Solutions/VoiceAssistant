/* models */
use crate::models::{
  response::Response,
  settings::SettingsModel,
  tts_config::{TtsConfig, TtsProvider},
};

/* sys lib */
use rodio::{Decoder, OutputStream, Sink};
use serde_json::Value;
use std::fs::File;
use std::io::BufReader;
use std::io::Cursor;

/* services */
use crate::services::{
  character_ai_tts::CharacterAiTtsService, google_tts::GoogleTtsService, local_tts::LocalTtsService,
};

#[allow(non_snake_case)]
pub struct TtsService {
  config: TtsConfig,
  characterAiService: Option<CharacterAiTtsService>,
  googleTtsService: Option<GoogleTtsService>,
  localTtsService: Option<LocalTtsService>,
}

impl TtsService {
  #[allow(non_snake_case)]
  pub fn new(config: TtsConfig) -> Self {
    let characterAiService = if let Some(charAiConfig) = config.characterAiConfig.clone() {
      Some(CharacterAiTtsService::new(charAiConfig))
    } else {
      None
    };

    let googleTtsService = if let Some(googleConfig) = config.googleConfig.clone() {
      Some(GoogleTtsService::new(googleConfig))
    } else {
      None
    };

    let localTtsService = if let Some(localConfig) = config.localConfig.clone() {
      Some(LocalTtsService::new(localConfig))
    } else {
      None
    };

    TtsService {
      config,
      characterAiService,
      googleTtsService,
      localTtsService,
    }
  }

  #[allow(non_snake_case)]
  async fn playAudio(&self, data: Vec<u8>) {
    tokio::task::spawn_blocking(move || {
      if let Ok((_stream, streamHandle)) = OutputStream::try_default() {
        if let Ok(sink) = Sink::try_new(&streamHandle) {
          if let Ok(source) = Decoder::new(Cursor::new(data)) {
            sink.append(source);
            sink.sleep_until_end();
          } else {
            eprintln!("Failed to decode audio data as supported format");
          }
        } else {
          eprintln!("Failed to create audio sink");
        }
      } else {
        eprintln!("Failed to get default audio output stream");
      }
    });
  }

  #[allow(non_snake_case)]
  pub async fn playFile(&self, path: &str) {
    let path = path.to_string();
    tokio::task::spawn_blocking(move || {
      if let Ok(file) = File::open(&path) {
        if let Ok((_stream, streamHandle)) = OutputStream::try_default() {
          if let Ok(sink) = Sink::try_new(&streamHandle) {
            let bufReader = BufReader::new(file);
            if let Ok(source) = Decoder::new(bufReader) {
              sink.append(source);
              sink.sleep_until_end();
            } else {
              eprintln!("Failed to decode audio file: {}", path);
            }
          } else {
            eprintln!("Failed to create audio sink for file: {}", path);
          }
        } else {
          eprintln!(
            "Failed to get default audio output stream for file: {}",
            path
          );
        }
      } else {
        eprintln!("Failed to open audio file: {}", path);
      }
    });
  }

  #[allow(non_snake_case)]
  pub async fn speak(&mut self, text: &str) -> Response {
    match self.config.selectedProvider {
      TtsProvider::CharacterAi => {
        if let Some(service) = &self.characterAiService {
          match service.textToSpeech(text).await {
            Ok(audioData) => {
              self.playAudio(audioData.clone()).await;
              Response::success(
                format!("Successfully played {} bytes of audio.", audioData.len()),
                Value::Null,
              )
            }
            Err(e) => Response::error(format!(
              "Failed to generate speech with Character AI: {}",
              e
            )),
          }
        } else {
          Response::error("Character AI TTS service not configured.".to_string())
        }
      }
      TtsProvider::Google => {
        if let Some(service) = &self.googleTtsService {
          match service.textToSpeech(text).await {
            Ok(audioData) => {
              self.playAudio(audioData.clone()).await;
              Response::success(
                format!("Successfully played {} bytes of audio.", audioData.len()),
                Value::Null,
              )
            }
            Err(e) => Response::error(format!("Failed to generate speech with Google: {}", e)),
          }
        } else {
          Response::error("Google TTS service not configured.".to_string())
        }
      }
      TtsProvider::Local => {
        if let Some(service) = &mut self.localTtsService {
          match service.textToSpeech(text).await {
            Ok(audioData) => {
              self.playAudio(audioData.clone()).await;
              Response::success(
                format!(
                  "Successfully played {} bytes of audio locally.",
                  audioData.len()
                ),
                Value::Null,
              )
            }
            Err(e) => Response::error(format!("Failed to generate speech locally: {}", e)),
          }
        } else {
          Response::error("Local TTS service not configured.".to_string())
        }
      }
    }
  }

  #[allow(non_snake_case)]
  pub fn updateConfig(&mut self, newConfig: TtsConfig) {
    self.config = newConfig.clone();
    self.characterAiService = if let Some(charAiConfig) = newConfig.characterAiConfig.clone() {
      Some(CharacterAiTtsService::new(charAiConfig))
    } else {
      None
    };
    self.googleTtsService = if let Some(googleConfig) = newConfig.googleConfig.clone() {
      Some(GoogleTtsService::new(googleConfig))
    } else {
      None
    };
    self.localTtsService = if let Some(localConfig) = newConfig.localConfig.clone() {
      Some(LocalTtsService::new(localConfig))
    } else {
      None
    };
  }

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    let provider = match settings.selectedTTS.as_str() {
      "Google TTS" => TtsProvider::Google,
      "Local TTS" => TtsProvider::Local,
      "Character AI" => TtsProvider::CharacterAi,
      _ => TtsProvider::Google,
    };
    let googleConfig = if settings.googleTtsApiKey.is_empty() {
      None
    } else {
      Some(
        serde_json::from_value(serde_json::json!({
          "apiKey": settings.googleTtsApiKey
        }))
        .unwrap(),
      )
    };
    let localConfig = if settings.localTtsAddress.is_empty() {
      None
    } else {
      Some(
        serde_json::from_value(serde_json::json!({
          "modelPath": settings.localTtsAddress
        }))
        .unwrap(),
      )
    };
    let characterAiConfig = if settings.characterAiTtsUserId.is_empty()
      || settings.characterAiTtsCharacterId.is_empty()
    {
      None
    } else {
      Some(
        serde_json::from_value(serde_json::json!({
          "userId": settings.characterAiTtsUserId,
          "characterId": settings.characterAiTtsCharacterId
        }))
        .unwrap(),
      )
    };
    let newConfig = TtsConfig {
      selectedProvider: provider,
      googleConfig: googleConfig,
      localConfig: localConfig,
      characterAiConfig: characterAiConfig,
    };
    self.updateConfig(newConfig);
  }
}
