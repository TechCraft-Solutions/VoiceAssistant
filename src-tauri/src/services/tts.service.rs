use crate::services::tts::audio;
use serde_json::Value;
use tauri::Manager;

use crate::errors::MutexResult;
use crate::models::{
  response::{Response, Status},
  settings::SettingsModel,
  tts_config::TtsConfig,
};
use crate::traits::tts::TtsServiceFactory;
use crate::utils::debug_logger::Logger;
use crate::utils::platform_utils::{kill_audio_processes, Platform};

pub struct TtsService {
  config: TtsConfig,
  logger: Logger,
  audio_capture_active: std::sync::atomic::AtomicBool,
  microphone_active: std::sync::atomic::AtomicBool,
  last_playback_time: std::sync::Mutex<Option<std::time::Instant>>,
  current_playback: std::sync::Arc<std::sync::Mutex<Option<tokio::process::Child>>>,
  app_handle: Option<tauri::AppHandle>,
}

impl TtsService {
  pub fn new(config: TtsConfig, logger: Logger, app_handle: Option<tauri::AppHandle>) -> Self {
    Self {
      config,
      logger,
      audio_capture_active: std::sync::atomic::AtomicBool::new(false),
      microphone_active: std::sync::atomic::AtomicBool::new(false),
      last_playback_time: std::sync::Mutex::new(None),
      current_playback: std::sync::Arc::new(std::sync::Mutex::new(None)),
      app_handle,
    }
  }

  pub fn set_app_audio_capture_active(&self, active: bool) {
    self
      .audio_capture_active
      .store(active, std::sync::atomic::Ordering::SeqCst);
  }

  pub fn is_app_audio_capture_active(&self) -> bool {
    self
      .audio_capture_active
      .load(std::sync::atomic::Ordering::SeqCst)
  }

  pub fn set_microphone_active(&self, active: bool) {
    self
      .microphone_active
      .store(active, std::sync::atomic::Ordering::SeqCst);
  }

  pub fn is_microphone_active(&self) -> bool {
    self
      .microphone_active
      .load(std::sync::atomic::Ordering::SeqCst)
  }

  pub fn should_ignore_microphone_input(&self) -> bool {
    if let Ok(last_time) = self.last_playback_time.lock() {
      if let Some(time) = *last_time {
        let elapsed = time.elapsed();
        return elapsed < std::time::Duration::from_secs(2);
      }
    }
    false
  }

  pub async fn speak(&mut self, data: &str, type_speak: &str) -> Response {
    self.logger.debug(&format!(
      "TTS Service: Starting to speak, type: {}, data length: {} characters",
      type_speak,
      data.len()
    ));

    self.stop_speech().await;

    match type_speak {
      "file" => match self.play_audio_file(data).await {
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
          Response::error(Status::Error, e)
        }
      },
      "text" => {
        if let Some(mut service) = self.config.create_service(self.logger.clone()) {
          let temp_dir = std::env::temp_dir().join("voice_assistant");
          if !temp_dir.exists() {
            std::fs::create_dir_all(&temp_dir).unwrap();
          }

          let temp_file = temp_dir
            .join(format!(
              "chat_{}.wav",
              std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
            ))
            .to_string_lossy()
            .to_string();

          match service.text_to_speech_file(data, &temp_file).await {
            Ok(()) => match self.play_audio_file(&temp_file).await {
              Ok(()) => {
                match audio::get_wav_duration(&temp_file) {
                  Ok(duration) => {
                    tokio::spawn(audio::schedule_file_deletion(
                      temp_file.clone(),
                      duration,
                      self.logger.clone(),
                    ));
                    self.logger.success(&format!(
                      "TTS Service: Successfully played {} TTS audio with duration {} seconds",
                      service.get_provider_name(),
                      duration
                    ));
                  }
                  Err(e) => {
                    self.logger.error(&format!(
                      "TTS Service: Failed to get WAV duration: {}, deleting immediately",
                      e
                    ));
                    let _ = std::fs::remove_file(&temp_file);
                  }
                }
                Response::success(
                  format!(
                    "Successfully played {} TTS audio.",
                    service.get_provider_name()
                  ),
                  Value::Null,
                )
              }
              Err(e) => {
                self
                  .logger
                  .error(&format!("TTS Service: Failed to play TTS file: {}", e));
                Response::error(Status::Error, format!("Failed to play TTS file: {}", e))
              }
            },
            Err(e) => {
              self.logger.error(&format!(
                "Failed to generate {} TTS audio: {}",
                service.get_provider_name(),
                e
              ));
              Response::error(
                Status::Error,
                format!(
                  "Failed to generate {} TTS audio: {}",
                  service.get_provider_name(),
                  e
                ),
              )
            }
          }
        } else {
          self.logger.error("TTS Service: TTS service not configured");
          Response::error(Status::Error, "TTS service not configured.".to_string())
        }
      }
      _ => {
        self
          .logger
          .error(&format!("TTS Service: Invalid speak type: {}", type_speak));
        Response::error(Status::Error, format!("Invalid speak type: {}", type_speak))
      }
    }
  }

  pub async fn stop_speech(&self) {
    self.logger.debug("TTS Service: Stopping speech");
    let playback = self.current_playback.clone();
    let child_opt = {
      let mut p = match playback.lock_result() {
        Ok(guard) => guard,
        Err(e) => {
          self
            .logger
            .error(&format!("Failed to lock playback for stop_speech: {}", e));
          return;
        }
      };
      p.take()
    };
    if let Some(mut child) = child_opt {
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

    kill_audio_processes();
  }

  pub fn set_from_settings(&mut self, settings: &SettingsModel) {
    self.logger.debug(&format!(
      "TTS Service: Updating configuration from settings, selected TTS: {}",
      settings.selected_tts
    ));

    self.config.set_from_settings(settings);

    self.logger.success(&format!(
      "TTS Service: Configuration updated successfully, new provider: {}",
      settings.selected_tts
    ));
  }

  pub async fn play_audio_file(&self, path: &str) -> Result<(), String> {
    self
      .logger
      .debug(&format!("TTS Service: Playing audio file: {}", path));

    if let Ok(mut last_time) = self.last_playback_time.lock() {
      *last_time = Some(std::time::Instant::now());
    }

    match Platform::current() {
      Platform::Windows => match tokio::process::Command::new("powershell")
        .arg("-c")
        .arg(format!(
          "(New-Object Media.SoundPlayer '{}').PlaySync()",
          path.replace("'", "''")
        ))
        .spawn()
      {
        Ok(child) => {
          {
            let mut playback = self.current_playback.lock_result()?;
            *playback = Some(child);
          }
          let logger = self.logger.clone();
          let playback = self.current_playback.clone();
          tokio::spawn(async move {
            let child = {
              let mut p = match playback.lock_result() {
                Ok(guard) => guard,
                Err(e) => {
                  logger.error(&format!("Failed to lock playback: {}", e));
                  return;
                }
              };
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
      Platform::MacOS => match tokio::process::Command::new("afplay").arg(path).spawn() {
        Ok(child) => {
          {
            let mut playback = self.current_playback.lock_result()?;
            *playback = Some(child);
          }
          let logger = self.logger.clone();
          let playback = self.current_playback.clone();
          tokio::spawn(async move {
            let child = {
              let mut p = match playback.lock_result() {
                Ok(guard) => guard,
                Err(e) => {
                  logger.error(&format!("Failed to lock playback: {}", e));
                  return;
                }
              };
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
      Platform::Linux => {
        #[cfg(target_os = "linux")]
        {
          use crate::services::tts::audio::rodio_player;
          if let Some(ref handle) = self.app_handle {
            if let Ok(()) = rodio_player::play_with_rodio(path, &self.logger, Some(handle)) {
              return Ok(());
            }
          }
        }

        let commands = vec![
          ("paplay", vec![] as Vec<&str>),
          ("aplay", vec![]),
          ("cvlc", vec!["--play-and-exit"]),
          ("play", vec![]),
          ("mpg123", vec![]),
          ("mplayer", vec![]),
        ];

        let mut last_error = String::new();
        for (cmd, args) in commands {
          let mut cmd_builder = tokio::process::Command::new(cmd);
          cmd_builder.arg(path);
          for arg in args {
            cmd_builder.arg(arg);
          }
          match cmd_builder.spawn() {
            Ok(child) => {
              self
                .logger
                .debug(&format!("TTS Service: Using {} to play audio", cmd));
              {
                let mut playback = self.current_playback.lock_result()?;
                *playback = Some(child);
              }
              let logger = self.logger.clone();
              let playback = self.current_playback.clone();
              tokio::spawn(async move {
                let child = {
                  let mut p = match playback.lock_result() {
                    Ok(guard) => guard,
                    Err(e) => {
                      logger.error(&format!("Failed to lock playback: {}", e));
                      return;
                    }
                  };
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
              last_error = format!("{}: {}", cmd, e);
              continue;
            }
          }
        }
        Err(format!(
          "No suitable audio player found on Linux. Tried: {}",
          last_error
        ))
      }
      _ => Err(format!(
        "Unsupported platform for system audio playback: {:?}",
        Platform::current()
      )),
    }
  }
}
