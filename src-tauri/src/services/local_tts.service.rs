/* sys lib */
use async_trait::async_trait;
use std::fs;
use tokio::process::Command;

/* models */
use crate::models::tts_config::LocalTtsConfig;

/* traits */
use crate::traits::tts::TtsServiceTrait;

pub struct LocalTtsService {
  config: LocalTtsConfig,
}

impl LocalTtsService {
  #[allow(non_snake_case)]
  pub fn new(config: LocalTtsConfig) -> Self {
    LocalTtsService { config }
  }

  #[allow(non_snake_case)]
  pub async fn textToSpeechFile(&mut self, text: &str, outputPath: &str) -> Result<(), String> {
    if let Some(parent) = std::path::Path::new(outputPath).parent() {
      fs::create_dir_all(parent)
        .map_err(|e| format!("Failed to create output directory: {}", e))?;
    }

    let cmd = format!(
      "echo '{}' | piper-tts --model '{}' --output_file '{}'",
      text.replace("'", "''"),
      self.config.modelPath.replace("'", "''"),
      outputPath.replace("'", "''")
    );

    let output = Command::new("sh")
      .arg("-c")
      .arg(cmd)
      .output()
      .await
      .map_err(|e| format!("Failed to execute command: {}", e))?;

    if output.status.success() {
      Ok(())
    } else {
      let stderr = String::from_utf8_lossy(&output.stderr);
      Err(format!("Piper failed: {}", stderr))
    }
  }
}

#[async_trait]
impl TtsServiceTrait for LocalTtsService {
  #[allow(non_snake_case)]
  async fn textToSpeechFile(&mut self, text: &str, outputPath: &str) -> Result<(), String> {
    self.textToSpeechFile(text, outputPath).await
  }

  fn getProviderName(&self) -> &'static str {
    "Local TTS"
  }
}
