/* sys lib */
use serde_json::Value;
use std::fs::File;
use std::io::Read;
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Emitter, Manager};
use tokio::time::{sleep, Duration};

/* models */
use crate::models::{response::Response, settings::SettingsModel, tts_config::TtsConfig};

/* helpers */
use crate::helpers::debug_logger::Logger;

/* traits */
use crate::traits::tts::TtsServiceFactory;

#[allow(non_snake_case)]
pub struct TtsService {
  config: TtsConfig,
  logger: Logger,
  audioCaptureActive: std::sync::atomic::AtomicBool,
  microphoneActive: std::sync::atomic::AtomicBool,
  lastPlaybackTime: std::sync::Mutex<Option<std::time::Instant>>,
  currentPlayback: std::sync::Arc<std::sync::Mutex<Option<tokio::process::Child>>>,
  appHandle: Option<AppHandle>,
}

#[allow(non_snake_case)]
impl TtsService {
  pub fn new(config: TtsConfig, logger: Logger, appHandle: Option<AppHandle>) -> Self {
    Self {
      config,
      logger,
      audioCaptureActive: std::sync::atomic::AtomicBool::new(false),
      microphoneActive: std::sync::atomic::AtomicBool::new(false),
      lastPlaybackTime: std::sync::Mutex::new(None),
      currentPlayback: std::sync::Arc::new(std::sync::Mutex::new(None)),
      appHandle,
    }
  }

  pub fn setAppAudioCaptureActive(&self, active: bool) {
    self
      .audioCaptureActive
      .store(active, std::sync::atomic::Ordering::SeqCst);
  }

  pub fn isAppAudioCaptureActive(&self) -> bool {
    self
      .audioCaptureActive
      .load(std::sync::atomic::Ordering::SeqCst)
  }

  pub fn setMicrophoneActive(&self, active: bool) {
    self
      .microphoneActive
      .store(active, std::sync::atomic::Ordering::SeqCst);
  }

  pub fn isMicrophoneActive(&self) -> bool {
    self
      .microphoneActive
      .load(std::sync::atomic::Ordering::SeqCst)
  }

  pub fn shouldIgnoreMicrophoneInput(&self) -> bool {
    if let Ok(lastTime) = self.lastPlaybackTime.lock() {
      if let Some(time) = *lastTime {
        let elapsed = time.elapsed();

        return elapsed < std::time::Duration::from_secs(2);
      }
    }
    false
  }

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
    if sampleRate * channels * bytesPerSample == 0.0 {
      return Ok(0.0);
    }
    let duration = dataSize / (sampleRate * channels * bytesPerSample);

    Ok(duration)
  }

  async fn scheduleFileDeletion(filePath: String, delaySeconds: f64) {
    let delay = Duration::from_secs_f64(delaySeconds + 30.0);
    sleep(delay).await;
    if let Err(e) = std::fs::remove_file(&filePath) {
      eprintln!("Failed to delete temporary audio file {}: {}", filePath, e);
    } else {
      println!("Deleted temporary audio file: {}", filePath);
    }
  }

  #[cfg(target_os = "android")]
  pub async fn playAudioFile(&self, path: &str) -> Result<(), String> {
    self
      .logger
      .debug(&format!("TTS Service: Playing audio file: {}", path));

    tokio::time::sleep(tokio::time::Duration::fromMillis(50)).await;

    let audioPath = if std::path::Path::new(path).is_absolute() {
      path.to_string()
    } else {
      if let Some(handle) = &self.appHandle {
        handle
          .path()
          .resolve(path, BaseDirectory::Resource)
          .map_err(|e| format!("Failed to resolve resource path: {}", e))?
          .to_string_lossy()
          .to_string()
      } else {
        path.to_string()
      }
    };

    self
      .logger
      .debug(&format!("TTS Service: Using audio path: {}", &audioPath));

    if !std::path::Path::new(&audioPath).exists() {
      self.logger.error(&format!(
        "TTS Service: Audio file does not exist: {}",
        &audioPath
      ));
      return Err(format!("Audio file does not exist: {}", &audioPath));
    }

    self
      .logger
      .debug("TTS Service: Audio file exists, proceeding with playback");

    let audioPathClone = audioPath.clone();
    let loggerClone = self.logger.clone();

    tokio::task::spawnBlocking(move || {
      loggerClone.debug("TTS Service: Starting audio playback with system command (Android)");
      // Android-specific playback logic will go here.
      // For now, we'll leave it as a placeholder.
      loggerClone.warn("TTS Service: Android playback is not yet implemented.");
    });

    self
      .logger
      .debug("TTS Service: Audio playback initiated (fire-and-forget)");
    Ok(())
  }

  #[cfg(not(target_os = "android"))]
  pub async fn playAudioFile(&self, path: &str) -> Result<(), String> {
    self
      .logger
      .debug(&format!("TTS Service: Playing audio file: {}", path));

    if let Ok(mut lastTime) = self.lastPlaybackTime.lock() {
      *lastTime = Some(std::time::Instant::now());
    }

    match std::env::consts::OS {
      "windows" => match tokio::process::Command::new("powershell")
        .arg("-c")
        .arg(&format!(
          "(New-Object Media.SoundPlayer '{}').PlaySync()",
          path.replace("'", "''")
        ))
        .spawn()
      {
        Ok(child) => {
          {
            let mut playback = self.currentPlayback.lock().unwrap();
            *playback = Some(child);
          }
          let logger = self.logger.clone();
          let playback = self.currentPlayback.clone();
          tokio::spawn(async move {
            let child = {
              let mut p = playback.lock().unwrap();
              p.take()
            };
            if let Some(mut child) = child {
              match child.wait().await {
                Ok(status) if status.success() => {
                  logger.success("TTS Service: System audio playback completed");
                }
                Ok(status) => {
                  logger.error(&format!(
                    "System audio command failed with status: {}",
                    status
                  ));
                }
                Err(e) => {
                  logger.error(&format!("Failed to wait for audio command: {}", e));
                }
              }
            }
          });
          Ok(())
        }
        Err(e) => Err(format!("Failed to start system audio command: {}", e)),
      },
      "macos" => match tokio::process::Command::new("afplay").arg(path).spawn() {
        Ok(child) => {
          {
            let mut playback = self.currentPlayback.lock().unwrap();
            *playback = Some(child);
          }
          let logger = self.logger.clone();
          let playback = self.currentPlayback.clone();
          tokio::spawn(async move {
            let child = {
              let mut p = playback.lock().unwrap();
              p.take()
            };
            if let Some(mut child) = child {
              match child.wait().await {
                Ok(status) if status.success() => {
                  logger.success("TTS Service: System audio playback completed");
                }
                Ok(status) => {
                  logger.error(&format!(
                    "System audio command failed with status: {}",
                    status
                  ));
                }
                Err(e) => {
                  logger.error(&format!("Failed to wait for audio command: {}", e));
                }
              }
            }
          });
          Ok(())
        }
        Err(e) => Err(format!("Failed to start system audio command: {}", e)),
      },
      "linux" => {
        use rodio::{source::Source, Decoder, OutputStream};
        let resolvedPath = if std::path::Path::new(path).is_absolute() {
          path.to_string()
        } else if let Some(handle) = &self.appHandle {
          handle
            .path()
            .resolve(path, BaseDirectory::Resource)
            .map_err(|e| format!("Failed to resolve resource path: {}", e))?
            .to_string_lossy()
            .to_string()
        } else {
          path.to_string()
        };
        let logger = self.logger.clone();
        let audioPath = resolvedPath.clone();

        match tokio::task::spawn_blocking(move || {
          let (_stream, stream_handle) = OutputStream::try_default().map_err(|e| e.to_string())?;
          let file = std::fs::File::open(&audioPath).map_err(|e| e.to_string())?;
          let source = Decoder::new(std::io::BufReader::new(file)).map_err(|e| e.to_string())?;
          stream_handle
            .play_raw(source.convert_samples())
            .map_err(|e| e.to_string())?;
          std::thread::sleep(std::time::Duration::from_secs(2));
          Ok::<(), String>(())
        })
        .await
        {
          Ok(Ok(_)) => {
            logger.success("TTS Service: Audio playback completed using rodio");
            Ok(())
          }
          Ok(Err(e)) => {
            logger.error(&format!("TTS Service: Rodio playback failed: {}", e));
            let commands = vec![
              ("paplay", vec![resolvedPath.clone()]),
              ("aplay", vec![resolvedPath.clone()]),
              (
                "cvlc",
                vec!["--play-and-exit".to_string(), resolvedPath.clone()],
              ),
              ("play", vec![resolvedPath.clone()]),
              ("mpg123", vec![resolvedPath.clone()]),
              ("mplayer", vec![resolvedPath.clone()]),
            ];

            let mut lastError = String::new();
            for (cmd, args) in commands {
              match tokio::process::Command::new(cmd).args(&args).spawn() {
                Ok(child) => {
                  self
                    .logger
                    .debug(&format!("TTS Service: Using {} to play audio", cmd));
                  {
                    let mut playback = self.currentPlayback.lock().unwrap();
                    *playback = Some(child);
                  }
                  let logger = self.logger.clone();
                  let playback = self.currentPlayback.clone();
                  tokio::spawn(async move {
                    let child = {
                      let mut p = playback.lock().unwrap();
                      p.take()
                    };
                    if let Some(mut child) = child {
                      match child.wait().await {
                        Ok(status) if status.success() => {
                          logger.success("TTS Service: System audio playback completed");
                        }
                        Ok(status) => {
                          logger.error(&format!(
                            "System audio command failed with status: {}",
                            status
                          ));
                        }
                        Err(e) => {
                          logger.error(&format!("Failed to wait for audio command: {}", e));
                        }
                      }
                    }
                  });
                  return Ok(());
                }
                Err(e) => {
                  lastError = format!("{}: {}", cmd, e);
                  continue;
                }
              }
            }
            Err(format!(
              "No suitable audio player found on Linux. Tried: {}",
              lastError
            ))
          }
          Err(e) => Err(format!("Failed to run audio playback: {}", e)),
        }
      }
      _ => Err(format!(
        "Unsupported platform for system audio playback: {}",
        std::env::consts::OS
      )),
    }
  }

  pub async fn speak(&mut self, data: &str, typeSpeak: &str) -> Response {
    self.logger.debug(&format!(
      "TTS Service: Starting to speak, type: {}, data length: {} characters",
      typeSpeak,
      data.len()
    ));

    self.stopSpeech().await;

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
          let tempDir = std::env::temp_dir().join("voice_assistant");
          if !tempDir.exists() {
            std::fs::create_dir_all(&tempDir).unwrap();
          }

          let tempFile = tempDir
            .join(format!(
              "chat_{}.wav",
              std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
            ))
            .to_string_lossy()
            .to_string();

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

  pub async fn stopSpeech(&self) {
    self.logger.debug("TTS Service: Stopping speech");
    let playback = self.currentPlayback.clone();
    let childOpt = {
      let mut p = playback.lock().unwrap();
      p.take()
    };
    if let Some(mut child) = childOpt {
      self
        .logger
        .debug("TTS Service: Killing audio playback process");
      let _ = child.kill().await;
      let _ = child.wait().await;
      self
        .logger
        .debug("TTS Service: Killed ongoing audio playback");
    } else {
      self
        .logger
        .debug("TTS Service: No ongoing audio playback to stop");
    }

    if std::env::consts::OS == "linux" {
      self
        .logger
        .debug("TTS Service: Killing any remaining paplay processes");
      let _ = tokio::process::Command::new("pkill")
        .arg("-f")
        .arg("paplay")
        .spawn();
    }
  }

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
