/* sys lib */
use base64::Engine;
use std::process::Command;

use crate::helpers::debug_logger::Logger;

pub struct ScreenshotHelper {
  logger: Logger,
}

impl ScreenshotHelper {
  pub fn new(logger: Logger) -> Self {
    logger.debug("ScreenshotHelper: Initializing");
    Self { logger }
  }

  pub async fn capture_screen(&self) -> Result<String, String> {
    self.logger.debug("ScreenshotHelper: Capturing screen");
    let output = if cfg!(target_os = "macos") {
      Command::new("screencapture")
        .args(["-r", "-x", "-t", "png", "/tmp/tauri_screenshot.png"])
        .output()
        .map_err(|e| {
          self.logger.error(&format!(
            "ScreenshotHelper: Failed to execute screencapture: {}",
            e
          ));
          format!("Failed to execute screencapture: {}", e)
        })?
    } else if cfg!(target_os = "windows") {
      return self.capture_with_system_command(None).await;
    } else {
      let output = Command::new("which").arg("gnome-screenshot").output();

      if output.is_ok() && output.as_ref().unwrap().status.success() {
        Command::new("gnome-screenshot")
          .args(["-f", "/tmp/tauri_screenshot.png"])
          .output()
          .map_err(|e| {
            self.logger.error(&format!(
              "ScreenshotHelper: Failed to execute gnome-screenshot: {}",
              e
            ));
            format!("Failed to execute gnome-screenshot: {}", e)
          })?
      } else {
        Command::new("which").arg("scrot").output().map_err(|e| {
          self.logger.error(&format!(
            "ScreenshotHelper: Failed to check for scrot: {}",
            e
          ));
          format!("Failed to check for scrot: {}", e)
        })?;

        Command::new("scrot")
          .args(["/tmp/tauri_screenshot.png"])
          .output()
          .map_err(|e| {
            self
              .logger
              .error(&format!("ScreenshotHelper: Failed to execute scrot: {}", e));
            format!("Failed to execute scrot: {}", e)
          })?
      }
    };

    if !output.status.success() {
      self.logger.error(&format!(
        "ScreenshotHelper: Screenshot command failed: {}",
        String::from_utf8_lossy(&output.stderr)
      ));
      return Err(format!(
        "Screenshot command failed: {}",
        String::from_utf8_lossy(&output.stderr)
      ));
    }

    let image_data = std::fs::read("/tmp/tauri_screenshot.png").map_err(|e| {
      self.logger.error(&format!(
        "ScreenshotHelper: Failed to read screenshot file: {}",
        e
      ));
      format!("Failed to read screenshot file: {}", e)
    })?;

    let base64_data = base64::engine::general_purpose::STANDARD.encode(&image_data);

    let _ = std::fs::remove_file("/tmp/tauri_screenshot.png");
    self
      .logger
      .debug("ScreenshotHelper: Screen capture completed successfully");

    Ok(base64_data)
  }

  pub async fn capture_window(&self, window_id: Option<u32>) -> Result<String, String> {
    self.logger.debug(&format!(
      "ScreenshotHelper: Capturing window {:?}",
      window_id
    ));
    if cfg!(target_os = "windows") {
      self.capture_with_system_command(window_id).await
    } else if cfg!(target_os = "macos") {
      self.capture_window_macos(window_id).await
    } else {
      self.capture_window_linux(window_id).await
    }
  }

  async fn capture_window_macos(&self, window_id: Option<u32>) -> Result<String, String> {
    if window_id.is_some() {
      tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
      self.capture_screen().await
    } else {
      self.capture_screen().await
    }
  }

  async fn capture_window_linux(&self, window_id: Option<u32>) -> Result<String, String> {
    if let Some(id) = window_id {
      let xdotool_check = Command::new("which").arg("xdotool").output();
      let import_check = Command::new("which").arg("import").output();

      if xdotool_check.is_ok()
        && xdotool_check.as_ref().unwrap().status.success()
        && import_check.is_ok()
        && import_check.as_ref().unwrap().status.success()
      {
        let temp_path = "/tmp/tauri_window_capture.png";

        let output = Command::new("bash")
          .args(["-c", &format!("import -window {} {}", id, temp_path)])
          .output()
          .map_err(|e| {
            self.logger.error(&format!(
              "ScreenshotHelper: Failed to execute import command: {}",
              e
            ));
            format!("Failed to execute import command: {}", e)
          })?;

        if !output.status.success() {
          self.logger.error(&format!(
            "ScreenshotHelper: Import command failed: {}",
            String::from_utf8_lossy(&output.stderr)
          ));
          return Err(format!(
            "Import command failed: {}",
            String::from_utf8_lossy(&output.stderr)
          ));
        }

        let image_data = std::fs::read(temp_path).map_err(|e| {
          self.logger.error(&format!(
            "ScreenshotHelper: Failed to read window capture file: {}",
            e
          ));
          format!("Failed to read window capture file: {}", e)
        })?;

        let base64_data = base64::engine::general_purpose::STANDARD.encode(&image_data);

        let _ = std::fs::remove_file(temp_path);
        self
          .logger
          .debug("ScreenshotHelper: Window capture completed successfully");

        Ok(base64_data)
      } else {
        self.logger.warn("ScreenshotHelper: Required tools (xdotool/import) not available, falling back to screen capture");
        self.capture_screen().await
      }
    } else {
      self.capture_screen().await
    }
  }

  async fn capture_with_system_command(&self, _window_id: Option<u32>) -> Result<String, String> {
    if cfg!(target_os = "windows") {
      self
        .logger
        .debug("ScreenshotHelper: Capturing with PowerShell");
      use std::time::{SystemTime, UNIX_EPOCH};
      let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
      let temp_path = format!("C:\\temp\\tauri_screenshot_{}.png", timestamp);

      let output = std::process::Command::new("powershell")
        .args([
          "-Command",
          &format!("Add-Type -AssemblyName System.Windows.Forms; Add-Type -AssemblyName System.Drawing; $bmp = New-Object System.Drawing.Bitmap([System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Width, [System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Height); $gfx = [System.Drawing.Graphics]::FromImage($bmp); $gfx.CopyFromScreen([System.Drawing.Point]::Empty, [System.Drawing.Point]::Empty, $bmp.Size); $bmp.Save('{}', [System.Drawing.Imaging.ImageFormat]::Png);", temp_path)
        ])
        .output()
        .map_err(|e| {
          self.logger.error(&format!("ScreenshotHelper: Failed to execute PowerShell: {}", e));
          format!("Failed to execute PowerShell: {}", e)
        })?;

      if !output.status.success() {
        self.logger.error(&format!(
          "ScreenshotHelper: PowerShell screenshot failed: {}",
          String::from_utf8_lossy(&output.stderr)
        ));
        return Err(format!(
          "PowerShell screenshot failed: {}",
          String::from_utf8_lossy(&output.stderr)
        ));
      }

      let image_data = std::fs::read(&temp_path).map_err(|e| {
        self.logger.error(&format!(
          "ScreenshotHelper: Failed to read screenshot file: {}",
          e
        ));
        format!("Failed to read screenshot file: {}", e)
      })?;

      let base64_data = base64::engine::general_purpose::STANDARD.encode(&image_data);

      let _ = std::fs::remove_file(&temp_path);
      self
        .logger
        .debug("ScreenshotHelper: Windows screen capture completed successfully");

      Ok(base64_data)
    } else {
      self.logger.error(
        "ScreenshotHelper: capture_with_system_command should not be called on non-Windows systems",
      );
      Err("capture_with_system_command should not be called on non-Windows systems".to_string())
    }
  }
}
