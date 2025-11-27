/* sys lib */
use serde_json::Value;
use std::fs::File;
use std::io::Read;
use std::process::Command;
use std::sync::{Arc, Mutex};
use tokio::time::{sleep, Duration};

/* models */
use crate::models::{response::Response, settings::SettingsModel, tts_config::TtsConfig};

/* traits */
use crate::traits::tts::TtsServiceFactory;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[allow(non_snake_case)]
pub struct TtsService {
  config: TtsConfig,
  currentProcess: Arc<Mutex<Option<std::process::Child>>>,
  logger: Option<Logger>,
}

impl TtsService {
  #[allow(non_snake_case)]
  pub fn new(config: TtsConfig) -> Self {
    TtsService {
      config,
      currentProcess: Arc::new(Mutex::new(None)),
      logger: None,
    }
  }

  #[allow(non_snake_case)]
  pub fn setLogger(&mut self, logger: Logger) {
    self.logger = Some(logger);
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
    if let Some(ref logger) = self.logger {
      logger.debug(&format!("TTS Service: Playing audio file: {}", path));
    }

    if let Some(mut child) = self.currentProcess.lock().unwrap().take() {
      if let Ok(_) = child.kill() {
        let _ = child.wait();
      }
      if let Some(ref logger) = self.logger {
        logger.debug("TTS Service: Killed existing audio process");
      }
    }

    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

    let process = Command::new("aplay")
      .arg("-q")
      .arg(path)
      .stdout(std::process::Stdio::null())
      .stderr(std::process::Stdio::null())
      .spawn()
      .map_err(|e| {
        if let Some(ref logger) = self.logger {
          logger.error(&format!("TTS Service: Failed to spawn aplay: {}", e));
        }
        format!("Failed to spawn aplay: {}", e)
      })?;

    *self.currentProcess.lock().unwrap() = Some(process);

    if let Some(ref logger) = self.logger {
      logger.success(&format!(
        "TTS Service: Successfully started playing audio file: {}",
        path
      ));
    }

    Ok(())
  }

  #[allow(non_snake_case)]
  pub async fn speak(&mut self, data: &str, typeSpeak: &str) -> Response {
    if let Some(ref logger) = self.logger {
      logger.debug(&format!(
        "TTS Service: Starting to speak, type: {}, data length: {} characters",
        typeSpeak,
        data.len()
      ));
    }

    if let Some(mut child) = self.currentProcess.lock().unwrap().take() {
      if let Ok(_) = child.kill() {
        let _ = child.wait();
      }
      if let Some(ref logger) = self.logger {
        logger.debug("TTS Service: Killed existing audio process before speaking");
      }
    }

    match typeSpeak {
      "file" => match self.playAudioFile(data).await {
        Ok(()) => {
          if let Some(ref logger) = self.logger {
            logger.success(&format!(
              "TTS Service: Successfully played audio file: {}",
              data
            ));
          }
          Response::success("Successfully played file.".to_string(), Value::Null)
        }
        Err(e) => {
          if let Some(ref logger) = self.logger {
            logger.error(&format!("TTS Service: Failed to play file: {}", e));
          }
          Response::error(format!("Failed to play file: {}", e))
        }
      },
      "text" => {
        if let Some(mut service) = self.config.createService() {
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
                    if let Some(ref logger) = self.logger {
                      logger.success(&format!(
                        "TTS Service: Successfully played {} TTS audio with duration {} seconds",
                        service.getProviderName(),
                        duration
                      ));
                    }
                  }
                  Err(e) => {
                    if let Some(ref logger) = self.logger {
                      logger.error(&format!(
                        "TTS Service: Failed to get WAV duration: {}, deleting immediately",
                        e
                      ));
                    }
                    eprintln!("Failed to get WAV duration: {}, deleting immediately", e);
                    let _ = std::fs::remove_file(&tempFile);
                  }
                }
                Response::success(
                  format!(
                    "Successfully played {} TTS audio.",
                    service.getProviderName()
                  ),
                  Value::Null,
                )
              }
              Err(e) => {
                if let Some(ref logger) = self.logger {
                  logger.error(&format!("TTS Service: Failed to play TTS file: {}", e));
                }
                Response::error(format!("Failed to play TTS file: {}", e))
              }
            },
            Err(e) => {
              if let Some(ref logger) = self.logger {
                logger.error(&format!(
                  "TTS Service: Failed to generate {} TTS audio: {}",
                  service.getProviderName(),
                  e
                ));
              }
              Response::error(format!(
                "Failed to generate {} TTS audio: {}",
                service.getProviderName(),
                e
              ))
            }
          }
        } else {
          if let Some(ref logger) = self.logger {
            logger.error("TTS Service: TTS service not configured");
          }
          Response::error("TTS service not configured.".to_string())
        }
      }
      _ => {
        if let Some(ref logger) = self.logger {
          logger.error(&format!("TTS Service: Invalid speak type: {}", typeSpeak));
        }
        Response::error(format!("Invalid speak type: {}", typeSpeak))
      }
    }
  }

  #[allow(non_snake_case)]
  pub fn stopSpeech(&self) {
    if let Some(ref logger) = self.logger {
      logger.debug("TTS Service: Stopping speech");
    }

    let mut locked = self.currentProcess.lock().unwrap();
    if let Some(child) = locked.as_mut() {
      match child.kill() {
        Ok(()) => {
          let _ = child.wait();
          if let Some(ref logger) = self.logger {
            logger.success("TTS Service: Successfully stopped speech");
          }
        }
        Err(e) => {
          if let Some(ref logger) = self.logger {
            logger.error(&format!("TTS Service: Failed to kill audio process: {}", e));
          }
          eprintln!("Failed to kill audio process: {}", e);
        }
      }
    } else {
      if let Some(ref logger) = self.logger {
        logger.debug("TTS Service: No active audio process to stop");
      }
      println!("No active audio process to stop");
    }
    *locked = None;
  }

  #[allow(non_snake_case)]
  pub fn cleanupFinishedProcesses(&self) {
    if let Some(ref logger) = self.logger {
      logger.debug("TTS Service: Cleaning up finished processes");
    }

    let mut locked = self.currentProcess.lock().unwrap();
    if let Some(child) = locked.as_mut() {
      match child.try_wait() {
        Ok(Some(_)) => {
          if let Some(ref logger) = self.logger {
            logger.debug("TTS Service: Process finished, cleaning up");
          }
          *locked = None;
        }
        Ok(None) => {
          if let Some(ref logger) = self.logger {
            logger.debug("TTS Service: Process still running");
          }
        }
        Err(e) => {
          if let Some(ref logger) = self.logger {
            logger.error(&format!(
              "TTS Service: Error checking process status: {}",
              e
            ));
          }
          eprintln!("Error checking process status: {}", e);
          *locked = None;
        }
      }
    } else if let Some(ref logger) = self.logger {
      logger.debug("TTS Service: No active process to clean up");
    }
  }

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    if let Some(ref logger) = self.logger {
      logger.debug(&format!(
        "TTS Service: Updating configuration from settings, selected TTS: {}",
        settings.selectedTTS
      ));
    }

    self.config.setFromSettings(settings);

    if let Some(ref logger) = self.logger {
      logger.success(&format!(
        "TTS Service: Configuration updated successfully, new provider: {}",
        settings.selectedTTS
      ));
    }
  }
}
