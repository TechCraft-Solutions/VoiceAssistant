/* sys lib */
use async_trait::async_trait;
use tokio::sync::Mutex;

/* traits */
use crate::traits::stt::SttServiceTrait;

/* models */
use crate::models::voice_config::VoiceConfig;

#[cfg(feature = "vosk")]
use vosk::{CompleteResult, DecodingState, Recognizer};

#[cfg(feature = "vosk")]
pub struct LocalSTTService {
  recognizer: Mutex<Recognizer>,
}

#[cfg(not(feature = "vosk"))]
pub struct LocalSTTService {
  _placeholder: i32,
}

#[cfg(feature = "vosk")]
impl LocalSTTService {
  #[allow(non_snake_case)]
  pub fn new(config: &VoiceConfig) -> Result<Self, String> {
    let model = config.loadVoskModel(&config.selectedLanguage)?;
    let recognizer = Recognizer::new(&model, 16000.0).ok_or("Failed to create recognizer")?;
    Ok(LocalSTTService {
      recognizer: Mutex::new(recognizer),
    })
  }

  #[allow(non_snake_case)]
  fn resampleAudio(&self, audioData: &[i16], inputSamplRate: u32) -> Vec<i16> {
    if inputSamplRate == 16000 {
      return audioData.to_vec();
    }

    let inputLen = audioData.len();
    let outputLen = (inputLen as f64 * 16000.0 / inputSamplRate as f64) as usize;

    if outputLen == 0 {
      return vec![];
    }

    let mut resampled = Vec::with_capacity(outputLen);
    for i in 0..outputLen {
      let inputIdx = (i as f64 * inputSamplRate as f64 / 16000.0) as usize;
      if inputIdx < inputLen {
        resampled.push(audioData[inputIdx]);
      }
    }

    resampled
  }

  #[allow(non_snake_case)]
  pub async fn recognizeSpeech(
    &self,
    audioBytes: &[i16],
    _language: &str,
  ) -> Result<String, String> {
    let mut recognizer = self.recognizer.lock().await;

    match recognizer.accept_waveform(audioBytes) {
      Ok(DecodingState::Finalized) => {
        let result = recognizer.final_result();

        match result {
          CompleteResult::Single(single) => {
            let text = single.text.trim().to_string();
            Ok(text)
          }
          CompleteResult::Multiple(results) => {
            let text = results
              .alternatives
              .first()
              .map(|alt| alt.text.trim().to_string())
              .ok_or("No alternatives found".to_string())?;
            Ok(text)
          }
        }
      }
      Ok(DecodingState::Running) => Ok("".to_string()),
      Ok(DecodingState::Failed) => {
        println!("Recognition failed");
        Err("Recognition failed".to_string())
      }
      Err(e) => {
        println!("Recognition error: {:?}", e);
        Err(format!("Recognition error: {:?}", e))
      }
    }
  }
}

#[cfg(not(feature = "vosk"))]
impl LocalSTTService {
  #[allow(non_snake_case)]
  pub fn new(config: &VoiceConfig) -> Result<Self, String> {
    Ok(LocalSTTService { _placeholder: 0 })
  }

  #[allow(non_snake_case)]
  pub async fn recognizeSpeech(
    &self,
    audioBytes: &[i16],
    _language: &str,
  ) -> Result<String, String> {
    Err("Vosk feature not enabled".to_string())
  }
}

#[async_trait]
impl SttServiceTrait for LocalSTTService {
  #[allow(non_snake_case)]
  async fn recognizeSpeech(&self, audioBytes: &[i16], language: &str) -> Result<String, String> {
    #[cfg(feature = "vosk")]
    {
      self.recognizeSpeech(audioBytes, language).await
    }
    #[cfg(not(feature = "vosk"))]
    {
      println!("Local STT not available - vosk feature is disabled");
      Ok("".to_string())
    }
  }

  fn getProviderName(&self) -> &'static str {
    "Local STT"
  }
}
