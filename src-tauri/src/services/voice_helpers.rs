/* sys lib */
use tauri::Emitter;
use tokio::time::{Duration, Instant};

/* models */
use crate::models::voice_config::VoiceConfig;

#[async_trait::async_trait]
#[allow(non_snake_case)]
pub trait AudioProcessor: Send + Sync {
  async fn processAudioChunk(&mut self, audioData: &[i16]) -> Result<Option<Vec<i16>>, String>;
  fn reset(&mut self);
}

#[allow(non_snake_case)]
pub struct ContinuousSpeechProcessor {
  audioBuffer: Vec<i16>,
  silenceThreshold: f32,
  minAudioLength: usize,
  maxAudioLength: usize,
  silenceDuration: Duration,
  lastAudioTime: Instant,
  isCommandMode: bool,
}

impl ContinuousSpeechProcessor {
  #[allow(non_snake_case)]
  pub fn new(sampleRate: u32, isCommandMode: bool) -> Self {
    let (silenceDuration, maxAudioLength) = if isCommandMode {
      (Duration::from_millis(300), (sampleRate * 3) as usize)
    } else {
      (Duration::from_millis(800), (sampleRate * 10) as usize)
    };

    Self {
      audioBuffer: Vec::new(),
      silenceThreshold: 0.015,
      minAudioLength: (sampleRate / 4) as usize,
      maxAudioLength,
      silenceDuration,
      lastAudioTime: Instant::now(),
      isCommandMode,
    }
  }

  #[allow(non_snake_case)]
  pub fn setMode(&mut self, isCommandMode: bool) {
    if self.isCommandMode != isCommandMode {
      self.isCommandMode = isCommandMode;
      let sampleRate = 16000u32;

      let (silenceDuration, maxAudioLength) = if isCommandMode {
        (Duration::from_millis(300), (sampleRate * 3) as usize)
      } else {
        (Duration::from_millis(800), (sampleRate * 10) as usize)
      };

      self.silenceDuration = silenceDuration;
      self.maxAudioLength = maxAudioLength;
    }
  }

  #[allow(non_snake_case)]
  fn isSilent(&self, audioChunk: &[i16]) -> bool {
    let sumSquares: f64 = audioChunk.iter().map(|&s| (s as f64).powi(2)).sum();
    let rms = (sumSquares / audioChunk.len() as f64).sqrt();
    let normalizedRms = rms / i16::MAX as f64;
    normalizedRms < self.silenceThreshold as f64
  }

  #[allow(non_snake_case)]
  pub fn addAudioChunk(&mut self, audioChunk: &[i16]) -> Option<&[i16]> {
    let isCurrentChunkSilent = self.isSilent(audioChunk);

    if !isCurrentChunkSilent {
      self.lastAudioTime = Instant::now();
    }

    self.audioBuffer.extend_from_slice(audioChunk);

    if self.audioBuffer.len() >= self.minAudioLength
      && self.lastAudioTime.elapsed() >= self.silenceDuration
    {
      Some(&self.audioBuffer)
    } else if self.audioBuffer.len() >= self.maxAudioLength {
      Some(&self.audioBuffer)
    } else {
      None
    }
  }

  #[allow(non_snake_case)]
  pub fn clearBuffer(&mut self) {
    self.audioBuffer.clear();
    self.lastAudioTime = Instant::now();
  }
}

#[async_trait::async_trait]
impl AudioProcessor for ContinuousSpeechProcessor {
  #[allow(non_snake_case)]
  async fn processAudioChunk(&mut self, audioData: &[i16]) -> Result<Option<Vec<i16>>, String> {
    if let Some(processedAudio) = self.addAudioChunk(audioData) {
      let audioBuffer = processedAudio.to_vec();
      self.clearBuffer();
      Ok(Some(audioBuffer))
    } else {
      Ok(None)
    }
  }

  fn reset(&mut self) {
    self.clearBuffer();
  }
}

#[allow(non_snake_case)]
pub fn resampleAudioChunk(audioData: &[i16], inputSampleRate: u32) -> Vec<i16> {
  if inputSampleRate == 16000 {
    return audioData.to_vec();
  }

  let inputLen = audioData.len();
  let outputLen = (inputLen as f64 * 16000.0 / inputSampleRate as f64) as usize;

  if outputLen == 0 {
    return vec![];
  }

  let mut resampled = Vec::with_capacity(outputLen);
  for i in 0..outputLen {
    let inputIdx = (i as f64 * inputSampleRate as f64 / 16000.0) as usize;
    if inputIdx < inputLen {
      resampled.push(audioData[inputIdx]);
    }
  }

  resampled
}

#[allow(non_snake_case)]
pub fn updateStateTimeout(
  state: &mut crate::services::voice::VoiceState,
  config: &VoiceConfig,
  appHandle: &tauri::AppHandle,
) -> Result<(), String> {
  match state {
    crate::services::voice::VoiceState::WaitingCommand(start) => {
      if start.elapsed() > Duration::from_secs(config.listeningTimeoutSeconds) {
        *state = crate::services::voice::VoiceState::Standby;
        let _ = appHandle.emit("CommandTimeout", serde_json::json!({}));
      }
    }
    _ => {}
  }
  Ok(())
}
