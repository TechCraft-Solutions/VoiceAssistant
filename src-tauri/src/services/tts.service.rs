/* sys lib */
use serde_json::Value;
use std::fs::File;
use std::io::Read;
use std::process::Command;
use std::sync::{Arc, Mutex};
use tokio::time::{sleep, Duration};

/* models */
use crate::models::{
  response::Response,
  settings::SettingsModel,
  tts_config::{TtsConfig, TtsProvider},
};

#[allow(non_snake_case)]
pub struct TtsService {
  config: TtsConfig,
  currentProcess: Arc<Mutex<Option<std::process::Child>>>,
}

impl TtsService {
  #[allow(non_snake_case)]
  pub fn new(config: TtsConfig) -> Self {
    TtsService {
      config,
      currentProcess: Arc::new(Mutex::new(None)),
    }
  }

  #[allow(non_snake_case)]
  fn getWavDuration(filePath: &str) -> Result<f64, String> {
    let mut file = File::open(filePath).map_err(|e| format!("Failed to open WAV file: {}", e))?;
    let mut header = [0u8; 44];

    file
      .read_exact(&mut header)
      .map_err(|e| format!("Failed to read WAV header: {}", e))?;

    if &header[0..4] != b"RIFF" || &header[8..12] != b"WAVE" {
      return Err("Invalid WAV file format".to_string());
    }

    let sampleRate = u32::from_le_bytes([header[24], header[25], header[26], header[27]]) as f64;

    let dataSize = u32::from_le_bytes([header[40], header[41], header[42], header[43]]) as f64;

    let channels = u16::from_le_bytes([header[22], header[23]]) as f64;

    let bitsPerSample = u16::from_le_bytes([header[34], header[35]]) as f64;

    let bytesPerSample = bitsPerSample / 8.0;
    let duration = dataSize / (sampleRate * channels * bytesPerSample);

    Ok(duration)
  }

  #[allow(non_snake_case)]
  async fn scheduleFileDeletion(filePath: String, delaySeconds: f64) {
    let delay = Duration::from_secs_f64(delaySeconds + 30.0);
    sleep(delay).await;
    if let Err(e) = std::fs::remove_file(&filePath) {
      eprintln!("Failed to delete temporary audio file {}: {}", filePath, e);
    } else {
      println!("Deleted temporary audio file: {}", filePath);
    }
  }

  #[allow(non_snake_case)]
  pub async fn playAudioFile(&self, path: &str) -> Result<(), String> {
    if let Some(mut child) = self.currentProcess.lock().unwrap().take() {
      if let Ok(_) = child.kill() {
        let _ = child.wait();
      }
    }

    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

    let process = Command::new("aplay")
      .arg("-q")
      .arg(path)
      .stdout(std::process::Stdio::null())
      .stderr(std::process::Stdio::null())
      .spawn()
      .map_err(|e| format!("Failed to spawn aplay: {}", e))?;

    *self.currentProcess.lock().unwrap() = Some(process);

    Ok(())
  }

  #[allow(non_snake_case)]
  pub async fn speak(&mut self, data: &str, typeSpeak: &str) -> Response {
    if let Some(mut child) = self.currentProcess.lock().unwrap().take() {
      if let Ok(_) = child.kill() {
        let _ = child.wait();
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
                  match Self::getWavDuration(&tempFile) {
                    Ok(duration) => {
                      tokio::spawn(Self::scheduleFileDeletion(tempFile.clone(), duration));
                    }
                    Err(e) => {
                      eprintln!("Failed to get WAV duration: {}, deleting immediately", e);
                      let _ = std::fs::remove_file(&tempFile);
                    }
                  }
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
                  match Self::getWavDuration(&tempFile) {
                    Ok(duration) => {
                      tokio::spawn(Self::scheduleFileDeletion(tempFile.clone(), duration));
                    }
                    Err(e) => {
                      eprintln!("Failed to get WAV duration: {}, deleting immediately", e);
                      let _ = std::fs::remove_file(&tempFile);
                    }
                  }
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
                  match Self::getWavDuration(&tempFile) {
                    Ok(duration) => {
                      tokio::spawn(Self::scheduleFileDeletion(tempFile.clone(), duration));
                    }
                    Err(e) => {
                      eprintln!("Failed to get WAV duration: {}, deleting immediately", e);
                      let _ = std::fs::remove_file(&tempFile);
                    }
                  }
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
    let mut locked = self.currentProcess.lock().unwrap();
    if let Some(child) = locked.as_mut() {
      match child.kill() {
        Ok(()) => {
          let _ = child.wait();
        }
        Err(e) => eprintln!("Failed to kill audio process: {}", e),
      }
    } else {
      println!("No active audio process to stop");
    }
    *locked = None;
  }

  #[allow(non_snake_case)]
  pub fn cleanupFinishedProcesses(&self) {
    let mut locked = self.currentProcess.lock().unwrap();
    if let Some(child) = locked.as_mut() {
      match child.try_wait() {
        Ok(Some(_)) => {
          *locked = None;
        }
        Ok(None) => {}
        Err(e) => {
          eprintln!("Error checking process status: {}", e);
          *locked = None;
        }
      }
    }
  }

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    self.config.setFromSettings(settings);
  }
}
