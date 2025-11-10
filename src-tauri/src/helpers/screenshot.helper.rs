/* sys lib */
use base64::Engine;
use std::process::Command;

#[allow(non_snake_case)]
pub struct ScreenshotHelper {}

impl ScreenshotHelper {
  #[allow(non_snake_case)]
  pub async fn captureScreen() -> Result<String, String> {
    let output = if cfg!(target_os = "macos") {
      Command::new("screencapture")
        .args(&["-r", "-x", "-t", "png", "/tmp/tauri_screenshot.png"])
        .output()
        .map_err(|e| format!("Failed to execute screencapture: {}", e))?
    } else if cfg!(target_os = "windows") {
      return Err("Windows screenshot capture is not implemented".to_string());
    } else {
      let output = Command::new("which").arg("gnome-screenshot").output();

      if output.is_ok() && output.as_ref().unwrap().status.success() {
        Command::new("gnome-screenshot")
          .args(&["-f", "/tmp/tauri_screenshot.png"])
          .output()
          .map_err(|e| format!("Failed to execute gnome-screenshot: {}", e))?
      } else {
        Command::new("which")
          .arg("scrot")
          .output()
          .map_err(|e| format!("Failed to check for scrot: {}", e))?;

        Command::new("scrot")
          .args(&["/tmp/tauri_screenshot.png"])
          .output()
          .map_err(|e| format!("Failed to execute scrot: {}", e))?
      }
    };

    if !output.status.success() {
      return Err(format!(
        "Screenshot command failed: {}",
        String::from_utf8_lossy(&output.stderr)
      ));
    }

    let imageData = std::fs::read("/tmp/tauri_screenshot.png")
      .map_err(|e| format!("Failed to read screenshot file: {}", e))?;

    let base64Data = base64::engine::general_purpose::STANDARD.encode(&imageData);

    let _ = std::fs::remove_file("/tmp/tauri_screenshot.png");

    Ok(base64Data)
  }

  #[allow(non_snake_case)]
  pub async fn captureWindow(_window_id: Option<u32>) -> Result<String, String> {
    Self::captureScreen().await
  }
}
