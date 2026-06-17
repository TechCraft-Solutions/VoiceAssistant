use std::fs::File;
use std::io::Read;
use tokio::time::{sleep, Duration};

use crate::utils::debug_logger::Logger;
use crate::utils::platform_utils::Platform;

pub fn get_wav_duration(file_path: &str) -> Result<f64, String> {
  let mut file = File::open(file_path).map_err(|e| format!("Failed to open WAV file: {}", e))?;
  let mut header = [0u8; 44];

  file
    .read_exact(&mut header)
    .map_err(|e| format!("Failed to read WAV header: {}", e))?;

  if &header[0..4] != b"RIFF" || &header[8..12] != b"WAVE" {
    return Err("Invalid WAV file format".to_string());
  }

  let sample_rate = u32::from_le_bytes([header[24], header[25], header[26], header[27]]) as f64;
  let data_size = u32::from_le_bytes([header[40], header[41], header[42], header[43]]) as f64;
  let channels = u16::from_le_bytes([header[22], header[23]]) as f64;
  let bits_per_sample = u16::from_le_bytes([header[34], header[35]]) as f64;

  let bytes_per_sample = bits_per_sample / 8.0;
  if sample_rate * channels * bytes_per_sample == 0.0 {
    return Ok(0.0);
  }
  let duration = data_size / (sample_rate * channels * bytes_per_sample);

  Ok(duration)
}

pub async fn schedule_file_deletion(file_path: String, delay_seconds: f64, logger: Logger) {
  let delay = Duration::from_secs_f64(delay_seconds + 30.0);
  sleep(delay).await;
  if let Err(e) = std::fs::remove_file(&file_path) {
    logger.error(&format!(
      "Failed to delete temporary audio file {}: {}",
      file_path, e
    ));
  } else {
    logger.debug(&format!("Deleted temporary audio file: {}", file_path));
  }
}

pub fn spawn_audio_player(path: &str) -> Result<tokio::process::Child, String> {
  match Platform::current() {
    Platform::Windows => tokio::process::Command::new("powershell")
      .arg("-c")
      .arg(format!(
        "(New-Object Media.SoundPlayer '{}').PlaySync()",
        path.replace("'", "''")
      ))
      .spawn()
      .map_err(|e| format!("Failed to start system audio command: {}", e)),
    Platform::MacOS => tokio::process::Command::new("afplay")
      .arg(path)
      .spawn()
      .map_err(|e| format!("Failed to start system audio command: {}", e)),
    Platform::Linux => {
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
        let mut cmd_builder = std::process::Command::new(cmd);
        cmd_builder.arg(path);
        for arg in args {
          cmd_builder.arg(arg);
        }
        if cmd_builder.spawn().is_ok() {
          return tokio::process::Command::new("sh")
            .arg("-c")
            .arg(format!("sleep 2 && pkill -f {}", cmd))
            .spawn()
            .map_err(|e| format!("Failed to spawn audio wrapper: {}", e));
        }
        last_error = cmd.to_string();
      }
      Err(format!(
        "No suitable audio player found on Linux. Last tried: {}",
        last_error
      ))
    }
    _ => Err(format!(
      "Unsupported platform for system audio playback: {:?}",
      Platform::current()
    )),
  }
}

#[cfg(target_os = "linux")]
pub mod rodio_player {
  use crate::utils::debug_logger::Logger;
  use rodio::{source::Source, Decoder, OutputStream};
  use std::path::Path;
  use tauri::path::BaseDirectory;
  use tauri::Manager;

  pub fn play_with_rodio(
    path: &str,
    logger: &Logger,
    app_handle: Option<&tauri::AppHandle>,
  ) -> Result<(), String> {
    let resolved_path = if Path::new(path).is_absolute() {
      path.to_string()
    } else if let Some(handle) = app_handle {
      handle
        .path()
        .resolve(path, BaseDirectory::Resource)
        .map_err(|e| format!("Failed to resolve resource path: {}", e))?
        .to_string_lossy()
        .to_string()
    } else {
      path.to_string()
    };

    std::thread::sleep(std::time::Duration::from_secs(2));

    let (_stream, stream_handle) = OutputStream::try_default().map_err(|e| e.to_string())?;
    let file = std::fs::File::open(&resolved_path).map_err(|e| e.to_string())?;
    let source = Decoder::new(std::io::BufReader::new(file)).map_err(|e| e.to_string())?;
    stream_handle
      .play_raw(source.convert_samples())
      .map_err(|e| e.to_string())?;

    logger.success("TTS Service: Audio playback completed using rodio");
    Ok(())
  }
}
