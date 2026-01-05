/* sys lib */
use tauri::Emitter;
use tokio::time::Duration;

/* models */
use crate::models::voice_config::VoiceConfig;

/* services */
use crate::services::voice::VoiceState;

#[async_trait::async_trait]
#[allow(non_snake_case)]
pub trait AudioProcessor: Send + Sync {
  async fn processAudioChunk(&mut self, audioData: &[i16]) -> Result<Option<Vec<i16>>, String>;
  fn reset(&mut self);
}

#[derive(Clone)]
#[allow(non_snake_case)]
pub struct ContinuousSpeechProcessor {
  audioBuffer: Vec<i16>,
  minAudioLength: usize,
  maxAudioLength: usize,
  isCommandMode: bool,
  isWakeWordMode: bool,
  isApplicationOnly: bool,
}

#[allow(non_snake_case)]
impl ContinuousSpeechProcessor {
  pub fn new(sampleRate: u32, isCommandMode: bool) -> Self {
    Self::newWithSource(sampleRate, isCommandMode, false)
  }

  pub fn newWithSource(sampleRate: u32, isCommandMode: bool, isApplicationOnly: bool) -> Self {
    Self::newWithModes(sampleRate, isCommandMode, false, isApplicationOnly)
  }

  pub fn newWithModes(
    sampleRate: u32,
    isCommandMode: bool,
    isWakeWordMode: bool,
    isApplicationOnly: bool,
  ) -> Self {
    let maxAudioLength = (sampleRate * 5) as usize;
    let minAudioLength = (sampleRate / 5) as usize;

    ContinuousSpeechProcessor {
      audioBuffer: Vec::new(),
      minAudioLength,
      maxAudioLength,
      isCommandMode,
      isWakeWordMode,
      isApplicationOnly,
    }
  }

  pub fn setMode(&mut self, isCommandMode: bool) {
    self.setModes(isCommandMode, false);
  }

  pub fn setApplicationOnly(&mut self, isApplicationOnly: bool) {
    self.isApplicationOnly = isApplicationOnly;
  }

  pub fn setModes(&mut self, isCommandMode: bool, isWakeWordMode: bool) {
    if self.isCommandMode != isCommandMode || self.isWakeWordMode != isWakeWordMode {
      self.isCommandMode = isCommandMode;
      self.isWakeWordMode = isWakeWordMode;
      let sampleRate = 16000u32;

      self.maxAudioLength = (sampleRate * 5) as usize;
      self.minAudioLength = (16000 / 5) as usize;
    }
  }

  pub fn addAudioChunk(&mut self, audioChunk: &[i16]) -> Option<&[i16]> {
    static BUFFER_DEBUG_COUNTER: std::sync::atomic::AtomicU32 =
      std::sync::atomic::AtomicU32::new(0);
    let bufferCounter = BUFFER_DEBUG_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if bufferCounter % 100 == 0 {
      println!(
        "📊 Audio buffer status: len={}, minLength={}, maxLength={}",
        self.audioBuffer.len(),
        self.minAudioLength,
        self.maxAudioLength
      );
    }

    self.audioBuffer.extend_from_slice(audioChunk);

    if self.audioBuffer.len() >= self.maxAudioLength {
      println!(
        "⏰ Max length reached: buffer length {} >= max {}",
        self.audioBuffer.len(),
        self.maxAudioLength
      );
      return Some(&self.audioBuffer);
    }

    None
  }

  pub fn clearBuffer(&mut self) {
    self.audioBuffer.clear();
  }
}

#[async_trait::async_trait]
#[allow(non_snake_case)]
impl AudioProcessor for ContinuousSpeechProcessor {
  async fn processAudioChunk(&mut self, audioData: &[i16]) -> Result<Option<Vec<i16>>, String> {
    if let Some(processedAudio) = self.addAudioChunk(audioData) {
      let mut audioBuffer = processedAudio.to_vec();

      audioBuffer = normalizeAudioChunk(&audioBuffer);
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
pub fn normalizeAudioChunk(audioData: &[i16]) -> Vec<i16> {
  if audioData.is_empty() {
    return Vec::new();
  }

  let maxAbs: i32 = audioData
    .iter()
    .map(|&s| (s as i32).abs())
    .max()
    .unwrap_or(1);

  if maxAbs > (i16::MAX as f32 * 0.8) as i32 {
    return audioData.to_vec();
  }

  let normalizationFactor = i16::MAX as f32 / maxAbs as f32;

  let mut normalized = Vec::with_capacity(audioData.len());
  for &sample in audioData {
    let normalizedSample =
      (sample as f32 * normalizationFactor).clamp(i16::MIN as f32, i16::MAX as f32) as i16;
    normalized.push(normalizedSample);
  }

  normalized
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
  state: &mut VoiceState,
  config: &VoiceConfig,
  appHandle: &tauri::AppHandle,
) -> Result<(), String> {
  match state {
    VoiceState::WaitingCommand(start) => {
      if start.elapsed() > Duration::from_secs(config.listeningTimeoutSeconds) {
        *state = VoiceState::Standby;
        let _ = appHandle.emit("CommandTimeout", serde_json::json!({}));
      }
    }
    _ => {}
  }
  Ok(())
}
