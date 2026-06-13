use async_trait::async_trait;
use std::fs;
use tokio::process::Command;

use crate::helpers::debug_logger::Logger;
use crate::models::tts_config::LocalTtsConfig;
use crate::traits::base::ProviderTrait;
use crate::traits::tts::TtsServiceTrait;

pub struct LocalTtsService {
  config: LocalTtsConfig,
  logger: Logger,
}

impl LocalTtsService {
  pub fn new(config: LocalTtsConfig, logger: Logger) -> Self {
    LocalTtsService { config, logger }
  }

  pub async fn text_to_speech_file(&mut self, text: &str, output_path: &str) -> Result<(), String> {
    self.logger.debug(&format!("Local TTS Service: Starting text-to-speech with text length: {} characters, model: {}, output: {}", text.len(), self.config.model_path, output_path));

    if let Some(parent) = std::path::Path::new(output_path).parent() {
      fs::create_dir_all(parent).map_err(|e| {
        self.logger.error(&format!(
          "Local TTS Service: Failed to create output directory: {}",
          e
        ));
        format!("Failed to create output directory: {}", e)
      })?;
    }

    let piper_cmd = format!(
      "echo '{}' | piper-tts --model '{}' --output_file '{}' 2>&1",
      text.replace("'", "''"),
      self.config.model_path.replace("'", "''"),
      output_path.replace("'", "''")
    );

    self.logger.debug(&format!(
      "Local TTS Service: Trying Piper command: {}",
      &piper_cmd[..std::cmp::min(piper_cmd.len(), 100)]
    ));

    let piper_output = Command::new("sh").arg("-c").arg(&piper_cmd).output().await;

    if let Ok(output) = piper_output {
      if output.status.success() {
        self.logger.success(&format!(
          "Local TTS Service: Successfully generated speech file with Piper at: {}",
          output_path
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

    let espeak_cmd = format!(
      "espeak-ng -v en-us -s 120 -w '{}' '{}'",
      output_path.replace("'", "''"),
      text.replace("'", "''")
    );

    self.logger.debug(&format!(
      "Local TTS Service: Trying espeak-ng command: {}",
      &espeak_cmd[..std::cmp::min(espeak_cmd.len(), 100)]
    ));

    let espeak_output = Command::new("sh")
      .arg("-c")
      .arg(espeak_cmd)
      .output()
      .await
      .map_err(|e| {
        self.logger.error(&format!(
          "Local TTS Service: Failed to execute espeak-ng command: {}",
          e
        ));
        format!("Failed to execute espeak-ng command: {}", e)
      })?;

    if espeak_output.status.success() {
      self.logger.success(&format!(
        "Local TTS Service: Successfully generated speech file with espeak-ng at: {}",
        output_path
      ));
      Ok(())
    } else {
      let stderr = String::from_utf8_lossy(&espeak_output.stderr);
      self
        .logger
        .error(&format!("Local TTS Service: espeak-ng failed: {}", stderr));
      Err(format!("espeak-ng failed: {}", stderr))
    }
  }
}

#[async_trait]
impl TtsServiceTrait for LocalTtsService {
  async fn text_to_speech_file(&mut self, text: &str, output_path: &str) -> Result<(), String> {
    self.text_to_speech_file(text, output_path).await
  }
}

impl ProviderTrait for LocalTtsService {
  fn get_provider_name(&self) -> &'static str {
    "Local TTS"
  }
}
