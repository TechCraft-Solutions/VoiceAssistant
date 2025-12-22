/* sys lib */
use serde_json::Value;
use std::fs::File;
use std::io::Read;
use tauri::{path::BaseDirectory, AppHandle, Manager};
use tokio::time::{sleep, Duration};

/* audio lib */
use std::process::Command;

/* models */
use crate::models::{response::Response, settings::SettingsModel, tts_config::TtsConfig};

/* traits */
use crate::traits::tts::TtsServiceFactory;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[allow(non_snake_case)]
pub struct TtsService {
  config: TtsConfig,
  appHandle: AppHandle,
  logger: Logger,
}

impl TtsService {
  #[allow(non_snake_case)]
  pub fn new(config: TtsConfig, appHandle: AppHandle, logger: Logger) -> Self {
    TtsService {
      config,
      appHandle,
      logger,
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
    self
      .logger
      .debug(&format!("TTS Service: Playing audio file: {}", path));

    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

    let resourcePath = self
      .appHandle
      .path()
      .resolve(path, BaseDirectory::Resource)
      .map_err(|e| format!("Failed to resolve resource path: {}", e))?
      .to_string_lossy()
      .to_string();

    self
      .logger
      .debug(&format!("TTS Service: Resolved path: {}", &resourcePath));

    if !std::path::Path::new(&resourcePath).exists() {
      self.logger.error(&format!(
        "TTS Service: Audio file does not exist: {}",
        &resourcePath
      ));
      return Err(format!("Audio file does not exist: {}", &resourcePath));
    }

    self
      .logger
      .debug("TTS Service: Audio file exists, proceeding with playback");

    let resourcePathClone = resourcePath.clone();
    let loggerClone = self.logger.clone();

    tokio::task::spawn_blocking(move || {
      loggerClone.debug("TTS Service: Starting audio playback with system command");

      let mut success = false;
      if cfg!(target_os = "linux") {
        let commands = vec![
          ("aplay", vec![resourcePathClone.as_str()]),
          ("play", vec![resourcePathClone.as_str()]),
          ("paplay", vec![resourcePathClone.as_str()]),
        ];

        for (command, args) in commands {
          loggerClone.debug(&format!(
            "TTS Service: Trying command: {} {:?}",
            command, args
          ));

          match Command::new(command).args(args).output() {
            Ok(output) => {
              if output.status.success() {
                loggerClone.success(&format!(
                  "TTS Service: Audio playback completed successfully using {}",
                  command
                ));
                success = true;
                break;
              } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                loggerClone.warn(&format!(
                  "TTS Service: Command {} failed: {}",
                  command, stderr
                ));
              }
            }
            Err(e) => {
              loggerClone.debug(&format!(
                "TTS Service: Command {} not available: {}",
                command, e
              ));
            }
          }
        }
      } else if cfg!(target_os = "macos") {
        let commands = vec![("afplay", vec![resourcePathClone.as_str()])];

        for (command, args) in commands {
          loggerClone.debug(&format!(
            "TTS Service: Trying command: {} {:?}",
            command, args
          ));

          match Command::new(command).args(args).output() {
            Ok(output) => {
              if output.status.success() {
                loggerClone.success(&format!(
                  "TTS Service: Audio playback completed successfully using {}",
                  command
                ));
                success = true;
                break;
              } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                loggerClone.warn(&format!(
                  "TTS Service: Command {} failed: {}",
                  command, stderr
                ));
              }
            }
            Err(e) => {
              loggerClone.debug(&format!(
                "TTS Service: Command {} not available: {}",
                command, e
              ));
            }
          }
        }
      } else if cfg!(target_os = "windows") {
        let powershell_cmd = format!(
          "(New-Object Media.SoundPlayer '{}').PlaySync()",
          resourcePathClone.replace("'", "''")
        );
        let commands = vec![("powershell", vec!["-c", &powershell_cmd])];

        for (command, args) in commands {
          loggerClone.debug(&format!(
            "TTS Service: Trying command: {} {:?}",
            command, args
          ));

          match Command::new(command).args(args).output() {
            Ok(output) => {
              if output.status.success() {
                loggerClone.success(&format!(
                  "TTS Service: Audio playback completed successfully using {}",
                  command
                ));
                success = true;
                break;
              } else {
                let stderr = String::from_utf8_lossy(&output.stderr);
                loggerClone.warn(&format!(
                  "TTS Service: Command {} failed: {}",
                  command, stderr
                ));
              }
            }
            Err(e) => {
              loggerClone.debug(&format!(
                "TTS Service: Command {} not available: {}",
                command, e
              ));
            }
          }
        }
      }

      if !success {
        loggerClone
          .error("TTS Service: All audio playback commands failed - no audio output available");
      }
    });

    self
      .logger
      .debug("TTS Service: Audio playback initiated (fire-and-forget)");
    Ok(())
  }

  #[allow(non_snake_case)]
  pub async fn speak(&mut self, data: &str, typeSpeak: &str) -> Response {
    self.logger.debug(&format!(
      "TTS Service: Starting to speak, type: {}, data length: {} characters",
      typeSpeak,
      data.len()
    ));

    let _ = self.stopSpeech();

    match typeSpeak {
      "file" => match self.playAudioFile(data).await {
        Ok(()) => {
          self.logger.success(&format!(
            "TTS Service: Successfully played audio file: {}",
            data
          ));
          Response::success("Successfully played file.".to_string(), Value::Null)
        }
        Err(e) => {
          self
            .logger
            .error(&format!("TTS Service: Failed to play file: {}", e));
          Response::error(format!("Failed to play file: {}", e))
        }
      },
      "text" => {
        if let Some(mut service) = self.config.createService(self.logger.clone()) {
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
                    self.logger.success(&format!(
                      "TTS Service: Successfully played {} TTS audio with duration {} seconds",
                      service.getProviderName(),
                      duration
                    ));
                  }
                  Err(e) => {
                    self.logger.error(&format!(
                      "TTS Service: Failed to get WAV duration: {}, deleting immediately",
                      e
                    ));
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
                self
                  .logger
                  .error(&format!("TTS Service: Failed to play TTS file: {}", e));
                Response::error(format!("Failed to play TTS file: {}", e))
              }
            },
            Err(e) => {
              self.logger.error(&format!(
                "Failed to generate {} TTS audio: {}",
                service.getProviderName(),
                e
              ));
              Response::error(format!(
                "Failed to generate {} TTS audio: {}",
                service.getProviderName(),
                e
              ))
            }
          }
        } else {
          self.logger.error("TTS Service: TTS service not configured");
          Response::error("TTS service not configured.".to_string())
        }
      }
      _ => {
        self
          .logger
          .error(&format!("TTS Service: Invalid speak type: {}", typeSpeak));
        Response::error(format!("Invalid speak type: {}", typeSpeak))
      }
    }
  }

  #[allow(non_snake_case)]
  pub fn stopSpeech(&self) {
    self.logger.debug("TTS Service: Stopping speech");

    self
      .logger
      .success("TTS Service: Speech stopping not needed for external commands");
  }

  #[allow(non_snake_case)]
  pub fn cleanupFinishedProcesses(&self) {
    self
      .logger
      .debug("TTS Service: No processes to clean up (using external commands)");
  }

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    self.logger.debug(&format!(
      "TTS Service: Updating configuration from settings, selected TTS: {}",
      settings.selectedTTS
    ));

    self.config.setFromSettings(settings);

    self.logger.success(&format!(
      "TTS Service: Configuration updated successfully, new provider: {}",
      settings.selectedTTS
    ));
  }
}
