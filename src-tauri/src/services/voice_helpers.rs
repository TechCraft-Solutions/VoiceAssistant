use crate::constants::SAMPLE_RATE;
use crate::helpers::debug_logger::Logger;

#[async_trait::async_trait]
pub trait AudioProcessor: Send + Sync {
  async fn process_audio_chunk(&mut self, audio_data: &[i16]) -> Result<Option<Vec<i16>>, String>;
  fn reset(&mut self);
}

#[derive(Clone)]
pub struct ContinuousSpeechProcessor {
  audio_buffer: Vec<i16>,
  min_audio_length: usize,
  max_audio_length: usize,
  is_command_mode: bool,
  is_wake_word_mode: bool,
  is_application_only: bool,
  logger: Logger,
}

impl ContinuousSpeechProcessor {
  pub fn new(sample_rate: u32, is_command_mode: bool, logger: Logger) -> Self {
    Self::new_with_source(sample_rate, is_command_mode, false, logger)
  }

  pub fn new_with_source(
    sample_rate: u32,
    is_command_mode: bool,
    is_application_only: bool,
    logger: Logger,
  ) -> Self {
    Self::new_with_modes(
      sample_rate,
      is_command_mode,
      false,
      is_application_only,
      logger,
    )
  }

  pub fn new_with_modes(
    sample_rate: u32,
    is_command_mode: bool,
    is_wake_word_mode: bool,
    is_application_only: bool,
    logger: Logger,
  ) -> Self {
    let max_audio_length = (sample_rate * 5) as usize;
    let min_audio_length = (sample_rate / 5) as usize;

    ContinuousSpeechProcessor {
      audio_buffer: Vec::new(),
      min_audio_length,
      max_audio_length,
      is_command_mode,
      is_wake_word_mode,
      is_application_only,
      logger,
    }
  }

  pub fn set_mode(&mut self, is_command_mode: bool) {
    self.set_modes(is_command_mode, false);
  }

  pub fn set_application_only(&mut self, is_application_only: bool) {
    self.is_application_only = is_application_only;
  }

  pub fn set_modes(&mut self, is_command_mode: bool, is_wake_word_mode: bool) {
    if self.is_command_mode != is_command_mode || self.is_wake_word_mode != is_wake_word_mode {
      self.is_command_mode = is_command_mode;
      self.is_wake_word_mode = is_wake_word_mode;
      let sample_rate = SAMPLE_RATE;

      self.max_audio_length = (sample_rate * 5) as usize;
      self.min_audio_length = (SAMPLE_RATE / 5) as usize;
    }
  }

  pub fn add_audio_chunk(&mut self, audio_chunk: &[i16]) -> Option<&[i16]> {
    static BUFFER_DEBUG_COUNTER: std::sync::atomic::AtomicU32 =
      std::sync::atomic::AtomicU32::new(0);
    let buffer_counter = BUFFER_DEBUG_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if buffer_counter.is_multiple_of(100) {
      self.logger.debug(&format!(
        "Audio buffer status: len={}, min_length={}, max_length={}",
        self.audio_buffer.len(),
        self.min_audio_length,
        self.max_audio_length
      ));
    }

    self.audio_buffer.extend_from_slice(audio_chunk);

    if self.audio_buffer.len() >= self.max_audio_length {
      self.logger.debug(&format!(
        "Max length reached: buffer length {} >= max {}",
        self.audio_buffer.len(),
        self.max_audio_length
      ));
      return Some(&self.audio_buffer);
    }

    None
  }

  pub fn clear_buffer(&mut self) {
    self.audio_buffer.clear();
  }
}

#[async_trait::async_trait]
impl AudioProcessor for ContinuousSpeechProcessor {
  async fn process_audio_chunk(&mut self, audio_data: &[i16]) -> Result<Option<Vec<i16>>, String> {
    if let Some(processed_audio) = self.add_audio_chunk(audio_data) {
      let mut audio_buffer = processed_audio.to_vec();

      audio_buffer = normalize_audio_chunk(&audio_buffer);
      self.clear_buffer();
      Ok(Some(audio_buffer))
    } else {
      Ok(None)
    }
  }

  fn reset(&mut self) {
    self.clear_buffer();
  }
}

pub fn normalize_audio_chunk(audio_data: &[i16]) -> Vec<i16> {
  if audio_data.is_empty() {
    return Vec::new();
  }

  let max_abs: i32 = audio_data
    .iter()
    .map(|&s| (s as i32).abs())
    .max()
    .unwrap_or(1);

  if max_abs > (i16::MAX as f32 * 0.8) as i32 {
    return audio_data.to_vec();
  }

  let normalization_factor = i16::MAX as f32 / max_abs as f32;

  let mut normalized = Vec::with_capacity(audio_data.len());
  for &sample in audio_data {
    let normalized_sample =
      (sample as f32 * normalization_factor).clamp(i16::MIN as f32, i16::MAX as f32) as i16;
    normalized.push(normalized_sample);
  }

  normalized
}
