use std::collections::HashMap;
use std::process::Command;

use crate::helpers::window::filter::is_gui_application_window;
use crate::helpers::window::x11::{get_app_class_linux, get_window_title};
use crate::helpers::window::{select_best_window, WindowInfo};

pub async fn list_windows_fallback() -> Result<Vec<WindowInfo>, String> {
  let which_xdotool = Command::new("which").arg("xdotool").output();
  if !which_xdotool.is_ok() || !which_xdotool.as_ref().unwrap().status.success() {
    return Err(
      "xdotool is not installed. Please install it with: sudo apt install xdotool".to_string(),
    );
  }

  let mut window_ids: Vec<u32> = Vec::new();

  let output = Command::new("xdotool")
    .args(&["search", "--onlyvisible", "--name", ".*"])
    .output();

  if let Ok(output) = output {
    if output.status.success() {
      let output_str = String::from_utf8(output.stdout)
        .map_err(|e| format!("Failed to parse xdotool output: {}", e))?;

      window_ids = output_str
        .trim()
        .lines()
        .filter_map(|line| line.trim().parse::<u32>().ok())
        .filter(|&id| id != 0)
        .collect();
    }
  }

  if window_ids.is_empty() {
    let output = Command::new("xdotool")
      .args(&["search", "--onlyvisible", "--class", ".*"])
      .output();

    if let Ok(output) = output {
      if output.status.success() {
        let output_str = String::from_utf8(output.stdout)
          .map_err(|e| format!("Failed to parse xdotool class output: {}", e))?;

        window_ids = output_str
          .trim()
          .lines()
          .filter_map(|line| line.trim().parse::<u32>().ok())
          .filter(|&id| id != 0)
          .filter(|&id| !window_ids.contains(&id))
          .collect();
      }
    }
  }

  if window_ids.is_empty() {
    let output = Command::new("xdotool")
      .args(&["search", "--onlyvisible", "--all"])
      .output();

    if let Ok(output) = output {
      if output.status.success() {
        let output_str = String::from_utf8(output.stdout)
          .map_err(|e| format!("Failed to parse xdotool all output: {}", e))?;

        window_ids = output_str
          .trim()
          .lines()
          .filter_map(|line| line.trim().parse::<u32>().ok())
          .filter(|&id| id != 0)
          .filter(|&id| !window_ids.contains(&id))
          .collect();
      }
    }
  }

  let mut windows = vec![WindowInfo {
    id: 0,
    pid: None,
    title: "Entire Screen".to_string(),
    app_name: "System".to_string(),
  }];

  let mut valid_windows = Vec::new();
  for &id in &window_ids {
    if is_gui_application_window(id).await {
      valid_windows.push(id);
    }
  }

  let mut app_windows: HashMap<String, Vec<(u32, String)>> = HashMap::new();

  for id in valid_windows {
    let title = get_window_title(id)
      .await
      .unwrap_or_else(|_| "".to_string());
    let app_name = get_app_class_linux(id)
      .await
      .unwrap_or_else(|_| "Application".to_string());

    app_windows
      .entry(app_name)
      .or_insert(Vec::new())
      .push((id, title));
  }

  let mut final_window_ids = Vec::new();
  for (_app, windows) in app_windows {
    if let Some(best_id) = select_best_window(windows) {
      final_window_ids.push(best_id);
    }
  }

  for id in final_window_ids {
    let title = get_window_title(id)
      .await
      .unwrap_or_else(|_| format!("Window {}", id));
    let app_name = get_app_class_linux(id)
      .await
      .unwrap_or_else(|_| "Application".to_string());
    let pid = crate::helpers::window::x11::get_window_pid(id).await;

    windows.push(WindowInfo {
      id,
      pid,
      title,
      app_name: app_name,
    });
  }

  Ok(windows)
}
