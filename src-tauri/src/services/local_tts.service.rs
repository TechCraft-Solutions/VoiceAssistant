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
  logger: Option<Logger>,
}

impl LocalTtsService {
  #[allow(non_snake_case)]
  pub fn new(config: LocalTtsConfig) -> Self {
    LocalTtsService {
      config,
      logger: None,
    }
  }

  #[allow(non_snake_case)]
  pub fn setLogger(&mut self, logger: Logger) {
    self.logger = Some(logger);
  }

  #[allow(non_snake_case)]
  pub async fn textToSpeechFile(&mut self, text: &str, outputPath: &str) -> Result<(), String> {
    if let Some(ref logger) = self.logger {
      logger.debug(&format!("Local TTS Service: Starting text-to-speech with text length: {} characters, model: {}, output: {}", text.len(), self.config.modelPath, outputPath));
    }

    if let Some(parent) = std::path::Path::new(outputPath).parent() {
      fs::create_dir_all(parent).map_err(|e| {
        if let Some(ref logger) = self.logger {
          logger.error(&format!(
            "Local TTS Service: Failed to create output directory: {}",
            e
          ));
        }
        format!("Failed to create output directory: {}", e)
      })?;
    }

    let cmd = format!(
      "echo '{}' | piper-tts --model '{}' --output_file '{}'",
      text.replace("'", "''"),
      self.config.modelPath.replace("'", "''"),
      outputPath.replace("'", "''")
    );

    if let Some(ref logger) = self.logger {
      logger.debug(&format!(
        "Local TTS Service: Executing command: {}",
        &cmd[..std::cmp::min(cmd.len(), 100)]
      ));
    }

    let output = Command::new("sh")
      .arg("-c")
      .arg(cmd)
      .output()
      .await
      .map_err(|e| {
        if let Some(ref logger) = self.logger {
          logger.error(&format!(
            "Local TTS Service: Failed to execute command: {}",
            e
          ));
        }
        format!("Failed to execute command: {}", e)
      })?;

    if output.status.success() {
      if let Some(ref logger) = self.logger {
        logger.success(&format!(
          "Local TTS Service: Successfully generated speech file at: {}",
          outputPath
        ));
      }
      Ok(())
    } else {
      let stderr = String::from_utf8_lossy(&output.stderr);
      if let Some(ref logger) = self.logger {
        logger.error(&format!("Local TTS Service: Piper failed: {}", stderr));
      }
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
