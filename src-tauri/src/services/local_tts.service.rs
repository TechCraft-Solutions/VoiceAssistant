/* sys lib */
use std::process::Stdio;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

/* models */
use crate::models::tts_config::LocalTtsConfig;

pub struct LocalTtsService {
  config: LocalTtsConfig,
}

#[allow(non_snake_case)]
fn expandTilde(path: &str) -> String {
  if path.starts_with("~") {
    if let Some(home) = std::env::var("HOME").ok() {
      return path.replacen("~", &home, 1);
    }
  }
  path.to_string()
}

impl LocalTtsService {
  #[allow(non_snake_case)]
  pub fn new(config: LocalTtsConfig) -> Self {
    LocalTtsService { config }
  }

  #[allow(non_snake_case)]
  pub async fn textToSpeech(&mut self, text: &str) -> Result<Vec<u8>, String> {
    let mut child = Command::new("piper")
      .arg("--model")
      .arg(expandTilde(&self.config.modelPath))
      .arg("--output_raw")
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(Stdio::piped())
      .spawn()
      .map_err(|e| format!("Failed to start piper: {}", e))?;

    if let Some(mut stdin) = child.stdin.take() {
      stdin
        .write_all(text.as_bytes())
        .await
        .map_err(|e| format!("Failed to write to piper stdin: {}", e))?;
      drop(stdin);
    }

    let output = child
      .wait_with_output()
      .await
      .map_err(|e| format!("Failed to wait for piper: {}", e))?;

    if output.status.success() {
      Ok(output.stdout)
    } else {
      let stderr = String::from_utf8_lossy(&output.stderr);
      Err(format!("Piper failed: {}", stderr))
    }
  }
}
