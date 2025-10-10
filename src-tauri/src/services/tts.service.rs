/* sys lib */
use serde_json::Value;
use std::process::Command;
use std::sync::{Arc, Mutex};

/* models */
use crate::models::{
  response::Response,
  settings::SettingsModel,
  tts_config::{TtsConfig, TtsProvider},
};

#[allow(non_snake_case)]
pub struct TtsService {
  config: TtsConfig,
  current_process: Arc<Mutex<Option<std::process::Child>>>,
}

impl TtsService {
  #[allow(non_snake_case)]
  pub fn new(config: TtsConfig) -> Self {
    TtsService {
      config,
      current_process: Arc::new(Mutex::new(None)),
    }
  }

  #[allow(non_snake_case)]
  pub async fn playAudioFile(&self, path: &str) -> Result<(), String> {
    println!("Playing audio file: {}", path);

    let process = Command::new("aplay")
      .arg("-q")
      .arg(path)
      .stdout(std::process::Stdio::null())
      .stderr(std::process::Stdio::null())
      .spawn()
      .map_err(|e| format!("Failed to spawn aplay: {}", e))?;

    *self.current_process.lock().unwrap() = Some(process);

    if let Some(child) = self.current_process.lock().unwrap().as_mut() {
      child
        .wait()
        .map_err(|e| format!("Failed to wait for process: {}", e))?;
    }

    *self.current_process.lock().unwrap() = None;

    Ok(())
  }

  #[allow(non_snake_case)]
  pub async fn speak(&mut self, data: &str, typeSpeak: &str) -> Response {
    if let Some(mut child) = self.current_process.lock().unwrap().take() {
      if let Ok(_) = child.kill() {
        println!("Killed previous playback process");
      }
    }

    match typeSpeak {
      "file" => match self.playAudioFile(data).await {
        Ok(()) => Response::success("Successfully played file.".to_string(), Value::Null),
        Err(e) => Response::error(format!("Failed to play file: {}", e)),
      },
      "text" => match self.config.selectedProvider {
        TtsProvider::CharacterAi => {
          if let Some(mut service) = self.config.getCharacterAiService() {
            let tempFile = format!(
              "/tmp/voice_assistant/chat_{}.wav",
              std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
            );

            match service.textToSpeechFile(data, &tempFile).await {
              Ok(()) => match self.playAudioFile(&tempFile).await {
                Ok(()) => {
                  let _ = std::fs::remove_file(&tempFile);
                  Response::success(
                    "Successfully played Character AI TTS audio.".to_string(),
                    Value::Null,
                  )
                }
                Err(e) => Response::error(format!("Failed to play TTS file: {}", e)),
              },
              Err(e) => {
                Response::error(format!("Failed to generate Character AI TTS audio: {}", e))
              }
            }
          } else {
            Response::error("Character AI TTS service not configured.".to_string())
          }
        }
        TtsProvider::Google => {
          if let Some(service) = self.config.getGoogleTtsService() {
            let tempFile = format!(
              "/tmp/voice_assistant/chat_{}.wav",
              std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
            );

            match service.textToSpeechFile(data, &tempFile).await {
              Ok(()) => match self.playAudioFile(&tempFile).await {
                Ok(()) => {
                  let _ = std::fs::remove_file(&tempFile);
                  Response::success(
                    "Successfully played Google TTS audio.".to_string(),
                    Value::Null,
                  )
                }
                Err(e) => Response::error(format!("Failed to play TTS file: {}", e)),
              },
              Err(e) => Response::error(format!("Failed to generate Google TTS audio: {}", e)),
            }
          } else {
            Response::error("Google TTS service not configured.".to_string())
          }
        }
        TtsProvider::Local => {
          if let Some(mut service) = self.config.getLocalTtsService() {
            let tempFile = format!(
              "/tmp/voice_assistant/chat_{}.wav",
              std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
            );

            match service.textToSpeechFile(data, &tempFile).await {
              Ok(()) => match self.playAudioFile(&tempFile).await {
                Ok(()) => {
                  let _ = std::fs::remove_file(&tempFile);
                  Response::success(
                    "Successfully played local TTS audio.".to_string(),
                    Value::Null,
                  )
                }
                Err(e) => Response::error(format!("Failed to play TTS file: {}", e)),
              },
              Err(e) => Response::error(format!("Failed to generate local TTS audio: {}", e)),
            }
          } else {
            Response::error("Local TTS service not configured.".to_string())
          }
        }
      },
      _ => Response::error(format!("Invalid speak type: {}", typeSpeak)),
    }
  }

  #[allow(non_snake_case)]
  pub fn stopSpeech(&self) {
    println!("Stopping current speech process");
    let mut locked = self.current_process.lock().unwrap();
    if let Some(child) = locked.as_mut() {
      println!("Attempting to kill process with PID {}", child.id());
      match child.kill() {
        Ok(()) => println!("Successfully sent kill signal to audio process"),
        Err(e) => eprintln!("Failed to kill audio process: {}", e),
      }
    } else {
      println!("No active audio process to stop");
    }
    *locked = None;
  }

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    self.config.setFromSettings(settings);
  }
}
