use std::process::Command;

use crate::helpers::window::{deduplicate_windows, WindowInfo};

pub async fn list_windows_x11_with_wmctrl() -> Result<Vec<WindowInfo>, String> {
  let which_wmctrl = Command::new("which").arg("wmctrl").output();
  if !which_wmctrl.is_ok() || !which_wmctrl.as_ref().unwrap().status.success() {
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

  let output_str = String::from_utf8(output.stdout)
    .map_err(|e| format!("Failed to parse wmctrl output: {}", e))?;

  let mut windows = vec![WindowInfo {
    id: 0,
    pid: None,
    title: "Entire Screen".to_string(),
    app_name: "System".to_string(),
  }];

  for line in output_str.lines() {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() >= 5 {
      let id = u32::from_str_radix(parts[0], 16).unwrap_or(0);
      let pid = parts[2].parse::<u32>().ok();
      let title = parts[4..].join(" ");

      if id != 0 && !title.is_empty() {
        let app_name = get_app_class_linux(id)
          .await
          .unwrap_or_else(|_| "Application".to_string());
        windows.push(WindowInfo {
          id,
          pid,
          title,
          app_name,
        });
      }
    }
  }

  deduplicate_windows(windows)
}

pub async fn get_window_title(window_id: u32) -> Result<String, String> {
  let mut title = String::new();
  let wm_name_output = Command::new("xprop")
    .args(&["-id", &window_id.to_string(), "WM_NAME"])
    .output();

  if let Ok(wm_name_output) = wm_name_output {
    if wm_name_output.status.success() {
      let output_str = String::from_utf8_lossy(&wm_name_output.stdout);

      for line in output_str.lines() {
        if line.contains("WM_NAME") && line.contains('"') {
          let parts: Vec<&str> = line.split('"').collect();
          if parts.len() >= 2 {
            let extracted_title = parts[1].to_string();
            if !extracted_title.is_empty() && extracted_title != "xwininfo" {
              title = extracted_title;
              break;
            }
          }
        }
      }
    }
  }

  if title.is_empty() {
    let title_output = Command::new("xdotool")
      .args(&["getwindowname", &window_id.to_string()])
      .output();

    if let Ok(title_output) = title_output {
      if title_output.status.success() {
        title = String::from_utf8(title_output.stdout)
          .unwrap_or_else(|_| format!("Window {}", window_id))
          .trim()
          .to_string();
      } else {
        title = format!("Window {}", window_id);
      }
    } else {
      title = format!("Window {}", window_id);
    }
  }

  Ok(title)
}

pub async fn get_window_pid(window_id: u32) -> Option<u32> {
  let output = Command::new("xprop")
    .args(&["-id", &window_id.to_string(), "_NET_WM_PID"])
    .output()
    .ok()?;

  if !output.status.success() {
    return None;
  }

  let output_str = String::from_utf8_lossy(&output.stdout);
  for line in output_str.lines() {
    if line.contains("_NET_WM_PID") && line.contains('=') {
      let parts: Vec<&str> = line.split('=').collect();
      if parts.len() >= 2 {
        return parts[1].trim().parse::<u32>().ok();
      }
    }
  }
  None
}

pub async fn get_app_class_linux(window_id: u32) -> Result<String, String> {
  let output = Command::new("xprop")
    .args(&["-id", &window_id.to_string(), "WM_CLASS"])
    .output()
    .map_err(|e| format!("Failed to execute xprop: {}", e))?;

  if !output.status.success() {
    return Err(format!(
      "Xprop command failed: {}",
      String::from_utf8_lossy(&output.stderr)
    ));
  }

  let output_str =
    String::from_utf8(output.stdout).map_err(|e| format!("Failed to parse xprop output: {}", e))?;

  for line in output_str.lines() {
    if line.contains("WM_CLASS") && line.contains('"') {
      let parts: Vec<&str> = line.split('"').collect();
      if parts.len() >= 3 {
        let class_name = parts[parts.len() - 2];
        if !class_name.is_empty() {
          return Ok(class_name.to_string());
        }
      }
    }
  }

  for line in output_str.lines() {
    if line.contains("WM_CLASS") && line.contains('"') {
      let parts: Vec<&str> = line.split('"').collect();
      if parts.len() >= 3 {
        let instance_name = parts[1];
        if !instance_name.is_empty() {
          return Ok(instance_name.to_string());
        }
      }
    }
  }

  let role_output = Command::new("xprop")
    .args(&["-id", &window_id.to_string(), "WM_WINDOW_ROLE"])
    .output();

  if let Ok(role_output) = role_output {
    if role_output.status.success() {
      let role_str = String::from_utf8(role_output.stdout).unwrap_or_default();

      for line in role_str.lines() {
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
