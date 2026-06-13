use std::fs::File;
use std::io::Read;
use tokio::time::{sleep, Duration};

use crate::helpers::debug_logger::Logger;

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
