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
      return Self::captureWithSystemCommand(None).await;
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
  pub async fn captureWindow(window_id: Option<u32>) -> Result<String, String> {
    if cfg!(target_os = "windows") {
      Self::captureWithSystemCommand(window_id).await
    } else if cfg!(target_os = "macos") {
      Self::captureWindowMacOS(window_id).await
    } else {
      Self::captureWindowLinux(window_id).await
    }
  }

  #[allow(non_snake_case)]
  async fn captureWindowMacOS(window_id: Option<u32>) -> Result<String, String> {
    if window_id.is_some() {
      tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
      Self::captureScreen().await
    } else {
      Self::captureScreen().await
    }
  }

  #[allow(non_snake_case)]
  async fn captureWindowLinux(window_id: Option<u32>) -> Result<String, String> {
    if let Some(id) = window_id {
      let xdotoolCheck = Command::new("which").arg("xdotool").output();
      let importCheck = Command::new("which").arg("import").output();

      if xdotoolCheck.is_ok()
        && xdotoolCheck.as_ref().unwrap().status.success()
        && importCheck.is_ok()
        && importCheck.as_ref().unwrap().status.success()
      {
        let tempPath = "/tmp/tauri_window_capture.png";

        let output = Command::new("bash")
          .args(&["-c", &format!("import -window {} {}", id, tempPath)])
          .output()
          .map_err(|e| format!("Failed to execute import command: {}", e))?;

        if !output.status.success() {
          return Err(format!(
            "Import command failed: {}",
            String::from_utf8_lossy(&output.stderr)
          ));
        }

        let imageData = std::fs::read(tempPath)
          .map_err(|e| format!("Failed to read window capture file: {}", e))?;

        let base64Data = base64::engine::general_purpose::STANDARD.encode(&imageData);

        let _ = std::fs::remove_file(tempPath);

        Ok(base64Data)
      } else {
        println!("Required tools (xdotool/import) not available, falling back to screen capture");
        Self::captureScreen().await
      }
    } else {
      Self::captureScreen().await
    }
  }

  #[allow(non_snake_case)]
  async fn captureWithSystemCommand(_window_id: Option<u32>) -> Result<String, String> {
    if cfg!(target_os = "windows") {
      use std::time::{SystemTime, UNIX_EPOCH};
      let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
      let tempPath = format!("C:\\temp\\tauri_screenshot_{}.png", timestamp);

      let output = std::process::Command::new("powershell")
        .args(&[
          "-Command",
          &format!("Add-Type -AssemblyName System.Windows.Forms; Add-Type -AssemblyName System.Drawing; $bmp = New-Object System.Drawing.Bitmap([System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Width, [System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Height); $gfx = [System.Drawing.Graphics]::FromImage($bmp); $gfx.CopyFromScreen([System.Drawing.Point]::Empty, [System.Drawing.Point]::Empty, $bmp.Size); $bmp.Save('{}', [System.Drawing.Imaging.ImageFormat]::Png);", tempPath)
        ])
        .output()
        .map_err(|e| format!("Failed to execute PowerShell: {}", e))?;

      if !output.status.success() {
        return Err(format!(
          "PowerShell screenshot failed: {}",
          String::from_utf8_lossy(&output.stderr)
        ));
      }

      let imageData =
        std::fs::read(&tempPath).map_err(|e| format!("Failed to read screenshot file: {}", e))?;

      let base64Data = base64::engine::general_purpose::STANDARD.encode(&imageData);

      let _ = std::fs::remove_file(&tempPath);

      Ok(base64Data)
    } else {
      Err("captureWithSystemCommand should not be called on non-Windows systems".to_string())
    }
  }
}
