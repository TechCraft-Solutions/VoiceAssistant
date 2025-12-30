/* sys lib */
use async_trait::async_trait;
use std::fs;
use tokio::process::Command;

/* models */
use crate::models::tts_config::LocalTtsConfig;

/* traits */
use crate::traits::tts::TtsServiceTrait;

/* helpers */
use crate::helpers::debug_logger::Logger;

pub struct LocalTtsService {
  config: LocalTtsConfig,
  logger: Logger,
}

impl LocalTtsService {
  #[allow(non_snake_case)]
  pub fn new(config: LocalTtsConfig, logger: Logger) -> Self {
    LocalTtsService { config, logger }
  }

  #[allow(non_snake_case)]
  pub async fn textToSpeechFile(&mut self, text: &str, outputPath: &str) -> Result<(), String> {
    self.logger.debug(&format!("Local TTS Service: Starting text-to-speech with text length: {} characters, model: {}, output: {}", text.len(), self.config.modelPath, outputPath));

    if let Some(parent) = std::path::Path::new(outputPath).parent() {
      fs::create_dir_all(parent).map_err(|e| {
        self.logger.error(&format!(
          "Local TTS Service: Failed to create output directory: {}",
          e
        ));
        format!("Failed to create output directory: {}", e)
      })?;
    }

    let piperCmd = format!(
      "echo '{}' | piper-tts --model '{}' --output_file '{}' 2>&1",
      text.replace("'", "''"),
      self.config.modelPath.replace("'", "''"),
      outputPath.replace("'", "''")
    );

    self.logger.debug(&format!(
      "Local TTS Service: Trying Piper command: {}",
      &piperCmd[..std::cmp::min(piperCmd.len(), 100)]
    ));

    let piperOutput = Command::new("sh").arg("-c").arg(&piperCmd).output().await;

    if let Ok(output) = piperOutput {
      if output.status.success() {
        self.logger.success(&format!(
          "Local TTS Service: Successfully generated speech file with Piper at: {}",
          outputPath
        ));
        return Ok(());
      } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        self.logger.warn(&format!(
          "Local TTS Service: Piper failed: {}, trying fallback TTS",
          stderr
        ));
      }
    } else {
      self
        .logger
        .warn("Local TTS Service: Piper command failed to execute, trying fallback TTS");
    }

    let espeakCmd = format!(
      "espeak-ng -v en-us -s 120 -w '{}' '{}'",
      outputPath.replace("'", "''"),
      text.replace("'", "''")
    );

    self.logger.debug(&format!(
      "Local TTS Service: Trying espeak-ng command: {}",
      &espeakCmd[..std::cmp::min(espeakCmd.len(), 100)]
    ));

    let espeakOutput = Command::new("sh")
      .arg("-c")
      .arg(espeakCmd)
      .output()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Local TTS Service: Failed to execute espeak-ng command: {}",
          e
        ));
        format!("Failed to execute espeak-ng command: {}", e)
      })?;

    if espeakOutput.status.success() {
      self.logger.success(&format!(
        "Local TTS Service: Successfully generated speech file with espeak-ng at: {}",
        outputPath
      ));
      Ok(())
    } else {
      let stderr = String::from_utf8_lossy(&espeakOutput.stderr);
      self
        .logger
        .error(&format!("Local TTS Service: espeak-ng failed: {}", stderr));
      Err(format!("espeak-ng failed: {}", stderr))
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
