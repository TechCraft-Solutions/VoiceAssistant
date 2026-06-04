use std::process::Command;

use crate::helpers::window::{deduplicateWindows, WindowInfo};

pub async fn listWindowsX11WithWmctrl() -> Result<Vec<WindowInfo>, String> {
  let whichWmctrl = Command::new("which").arg("wmctrl").output();
  if !whichWmctrl.is_ok() || !whichWmctrl.as_ref().unwrap().status.success() {
    return Err(
      "wmctrl is not installed. Please install it with: sudo apt install wmctrl".to_string(),
    );
  }

  let output = Command::new("wmctrl")
    .args(&["-l", "-p"])
    .output()
    .map_err(|e| format!("Failed to execute wmctrl: {}", e))?;

  if !output.status.success() {
    return Err(format!(
      "wmctrl command failed: {}",
      String::from_utf8_lossy(&output.stderr)
    ));
  }

  let outputStr = String::from_utf8(output.stdout)
    .map_err(|e| format!("Failed to parse wmctrl output: {}", e))?;

  let mut windows = vec![WindowInfo {
    id: 0,
    pid: None,
    title: "Entire Screen".to_string(),
    appName: "System".to_string(),
  }];

  for line in outputStr.lines() {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() >= 5 {
      let id = u32::from_str_radix(parts[0], 16).unwrap_or(0);
      let pid = parts[2].parse::<u32>().ok();
      let title = parts[4..].join(" ");

      if id != 0 && !title.is_empty() {
        let appName = getAppClassLinux(id)
          .await
          .unwrap_or_else(|_| "Application".to_string());
        windows.push(WindowInfo {
          id,
          pid,
          title,
          appName,
        });
      }
    }
  }

  deduplicateWindows(windows)
}

pub async fn getWindowTitle(windowId: u32) -> Result<String, String> {
  let mut title = String::new();
  let wmNameOutput = Command::new("xprop")
    .args(&["-id", &windowId.to_string(), "WM_NAME"])
    .output();

  if let Ok(wmNameOutput) = wmNameOutput {
    if wmNameOutput.status.success() {
      let outputStr = String::from_utf8_lossy(&wmNameOutput.stdout);

      for line in outputStr.lines() {
        if line.contains("WM_NAME") && line.contains('"') {
          let parts: Vec<&str> = line.split('"').collect();
          if parts.len() >= 2 {
            let extractedTitle = parts[1].to_string();
            if !extractedTitle.is_empty() && extractedTitle != "xwininfo" {
              title = extractedTitle;
              break;
            }
          }
        }
      }
    }
  }

  if title.is_empty() {
    let titleOutput = Command::new("xdotool")
      .args(&["getwindowname", &windowId.to_string()])
      .output();

    if let Ok(titleOutput) = titleOutput {
      if titleOutput.status.success() {
        title = String::from_utf8(titleOutput.stdout)
          .unwrap_or_else(|_| format!("Window {}", windowId))
          .trim()
          .to_string();
      } else {
        title = format!("Window {}", windowId);
      }
    } else {
      title = format!("Window {}", windowId);
    }
  }

  Ok(title)
}

pub async fn getWindowPid(windowId: u32) -> Option<u32> {
  let output = Command::new("xprop")
    .args(&["-id", &windowId.to_string(), "_NET_WM_PID"])
    .output()
    .ok()?;

  if !output.status.success() {
    return None;
  }

  let outputStr = String::from_utf8_lossy(&output.stdout);
  for line in outputStr.lines() {
    if line.contains("_NET_WM_PID") && line.contains('=') {
      let parts: Vec<&str> = line.split('=').collect();
      if parts.len() >= 2 {
        return parts[1].trim().parse::<u32>().ok();
      }
    }
  }
  None
}

pub async fn getAppClassLinux(windowId: u32) -> Result<String, String> {
  let output = Command::new("xprop")
    .args(&["-id", &windowId.to_string(), "WM_CLASS"])
    .output()
    .map_err(|e| format!("Failed to execute xprop: {}", e))?;

  if !output.status.success() {
    return Err(format!(
      "Xprop command failed: {}",
      String::from_utf8_lossy(&output.stderr)
    ));
  }

  let outputStr =
    String::from_utf8(output.stdout).map_err(|e| format!("Failed to parse xprop output: {}", e))?;

  for line in outputStr.lines() {
    if line.contains("WM_CLASS") && line.contains('"') {
      let parts: Vec<&str> = line.split('"').collect();
      if parts.len() >= 3 {
        let className = parts[parts.len() - 2];
        if !className.is_empty() {
          return Ok(className.to_string());
        }
      }
    }
  }

  for line in outputStr.lines() {
    if line.contains("WM_CLASS") && line.contains('"') {
      let parts: Vec<&str> = line.split('"').collect();
      if parts.len() >= 3 {
        let instanceName = parts[1];
        if !instanceName.is_empty() {
          return Ok(instanceName.to_string());
        }
      }
    }
  }

  let roleOutput = Command::new("xprop")
    .args(&["-id", &windowId.to_string(), "WM_WINDOW_ROLE"])
    .output();

  if let Ok(roleOutput) = roleOutput {
    if roleOutput.status.success() {
      let roleStr = String::from_utf8(roleOutput.stdout).unwrap_or_default();

      for line in roleStr.lines() {
        if line.contains("WM_WINDOW_ROLE") && line.contains('"') {
          let parts: Vec<&str> = line.split('"').collect();
          if parts.len() >= 2 {
            let role = parts[1];
            if !role.is_empty() {
              return Ok(role.to_string());
            }
          }
        }
      }
    }
  }

  Err("Could not extract application name".to_string())
}
