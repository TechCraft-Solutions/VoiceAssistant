/* sys lib */
use base64::Engine;
use std::process::Command;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WindowInfo {
  pub id: u32,
  pub title: String,
  pub app_name: String,
}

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
      let xdotool_check = Command::new("which").arg("xdotool").output();
      let import_check = Command::new("which").arg("import").output();

      if xdotool_check.is_ok()
        && xdotool_check.as_ref().unwrap().status.success()
        && import_check.is_ok()
        && import_check.as_ref().unwrap().status.success()
      {
        let temp_path = "/tmp/tauri_window_capture.png";

        let output = Command::new("bash")
          .args(&["-c", &format!("import -window {} {}", id, temp_path)])
          .output()
          .map_err(|e| format!("Failed to execute import command: {}", e))?;

        if !output.status.success() {
          return Err(format!(
            "Import command failed: {}",
            String::from_utf8_lossy(&output.stderr)
          ));
        }

        let imageData = std::fs::read(temp_path)
          .map_err(|e| format!("Failed to read window capture file: {}", e))?;

        let base64Data = base64::engine::general_purpose::STANDARD.encode(&imageData);

        let _ = std::fs::remove_file(temp_path);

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
      let temp_path = format!("C:\\temp\\tauri_screenshot_{}.png", timestamp);

      let output = std::process::Command::new("powershell")
        .args(&[
          "-Command",
          &format!("Add-Type -AssemblyName System.Windows.Forms; Add-Type -AssemblyName System.Drawing; $bmp = New-Object System.Drawing.Bitmap([System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Width, [System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Height); $gfx = [System.Drawing.Graphics]::FromImage($bmp); $gfx.CopyFromScreen([System.Drawing.Point]::Empty, [System.Drawing.Point]::Empty, $bmp.Size); $bmp.Save('{}', [System.Drawing.Imaging.ImageFormat]::Png);", temp_path)
        ])
        .output()
        .map_err(|e| format!("Failed to execute PowerShell: {}", e))?;

      if !output.status.success() {
        return Err(format!(
          "PowerShell screenshot failed: {}",
          String::from_utf8_lossy(&output.stderr)
        ));
      }

      let image_data =
        std::fs::read(&temp_path).map_err(|e| format!("Failed to read screenshot file: {}", e))?;

      let base64_data = base64::engine::general_purpose::STANDARD.encode(&image_data);

      let _ = std::fs::remove_file(&temp_path);

      Ok(base64_data)
    } else {
      Err("captureWithSystemCommand should not be called on non-Windows systems".to_string())
    }
  }

  #[allow(non_snake_case)]
  pub async fn listWindows() -> Result<Vec<WindowInfo>, String> {
    let windows = if cfg!(target_os = "windows") {
      Self::listWindowsWindows().await
    } else if cfg!(target_os = "macos") {
      Self::listWindowsMacOS().await
    } else {
      Self::listWindowsLinux().await
    };

    windows
  }

  #[allow(non_snake_case)]
  async fn listWindowsWindows() -> Result<Vec<WindowInfo>, String> {
    Ok(vec![WindowInfo {
      id: 0,
      title: "Entire Screen".to_string(),
      app_name: "System".to_string(),
    }])
  }

  #[allow(non_snake_case)]
  async fn listWindowsMacOS() -> Result<Vec<WindowInfo>, String> {
    let script = r#"
      tell application "System Events"
        set processList to every process whose background only is false
        set windowList to {}
        repeat with proc in processList
          set procName to name of proc
          set procWindows to name of every window of proc
          repeat with i from 1 to number of items in procWindows
            set winName to item i of procWindows
            if winName is not "" then
              set end of windowList to procName & "|" & winName
            end if
          end repeat
        end repeat
        return windowList
      end tell
    "#;

    let output = Command::new("osascript")
      .args(&["-e", script])
      .output()
      .map_err(|e| format!("Failed to execute osascript: {}", e))?;

    if !output.status.success() {
      return Err(format!(
        "AppleScript command failed: {}",
        String::from_utf8_lossy(&output.stderr)
      ));
    }

    let output_str = String::from_utf8(output.stdout)
      .map_err(|e| format!("Failed to parse AppleScript output: {}", e))?;

    let mut windows = vec![WindowInfo {
      id: 0,
      title: "Entire Screen".to_string(),
      app_name: "System".to_string(),
    }];

    let mut id_counter = 1;
    for line in output_str.trim().split('\n') {
      if !line.trim().is_empty() {
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() >= 2 {
          let app_name = parts[0].trim().to_string();
          let window_title = parts[1].trim().to_string();

          if !window_title.is_empty() {
            windows.push(WindowInfo {
              id: id_counter,
              title: window_title,
              app_name,
            });
            id_counter += 1;
          }
        }
      }
    }

    Ok(windows)
  }

  #[allow(non_snake_case)]
  async fn listWindowsLinux() -> Result<Vec<WindowInfo>, String> {
    let which_output = Command::new("which").arg("xdotool").output();

    if which_output.is_ok() && which_output.as_ref().unwrap().status.success() {
      let output = Command::new("xdotool")
        .args(&["search", "--onlyvisible", "--name", ".*"])
        .output()
        .map_err(|e| format!("Failed to execute xdotool: {}", e))?;

      if !output.status.success() {
        return Err(format!(
          "Xdotool command failed: {}",
          String::from_utf8_lossy(&output.stderr)
        ));
      }

      let output_str = String::from_utf8(output.stdout)
        .map_err(|e| format!("Failed to parse xdotool output: {}", e))?;

      let window_ids: Vec<u32> = output_str
        .trim()
        .lines()
        .filter_map(|line| line.trim().parse::<u32>().ok())
        .collect();

      let mut windows = vec![WindowInfo {
        id: 0,
        title: "Entire Screen".to_string(),
        app_name: "System".to_string(),
      }];

      for id in window_ids {
        let title_output = Command::new("xdotool")
          .args(&["getwindowname", &id.to_string()])
          .output();

        if let Ok(title_output) = title_output {
          if title_output.status.success() {
            let title = String::from_utf8(title_output.stdout)
              .unwrap_or_else(|_| format!("Window {}", id))
              .trim()
              .to_string();

            windows.push(WindowInfo {
              id,
              title,
              app_name: "Application".to_string(),
            });
          }
        }
      }

      Ok(windows)
    } else {
      Ok(vec![WindowInfo {
        id: 0,
        title: "Entire Screen".to_string(),
        app_name: "System".to_string(),
      }])
    }
  }
}
