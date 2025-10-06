/* sys lib */
use rodio::{Decoder, OutputStream, Sink};
use serde_json::Value;
use std::fs::File;
use std::io::BufReader;
use std::io::Cursor;

/* models */
use crate::models::{
  response::Response,
  settings::SettingsModel,
  tts_config::{TtsConfig, TtsProvider},
};

#[allow(non_snake_case)]
pub struct TtsService {
  config: TtsConfig,
}

impl TtsService {
  #[allow(non_snake_case)]
  pub fn new(config: TtsConfig) -> Self {
    TtsService { config }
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
        if let Some(service) = self.config.getCharacterAiService() {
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
        if let Some(service) = self.config.getGoogleTtsService() {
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
        if let Some(mut service) = self.config.getLocalTtsService() {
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
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    self.config.setFromSettings(settings);
  }
}
