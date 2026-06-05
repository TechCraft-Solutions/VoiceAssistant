use std::process::Command;

use crate::helpers::window::{deduplicate_windows, WindowInfo};

pub async fn list_windows_hyprland() -> Result<Vec<WindowInfo>, String> {
  let which_hyprctl = Command::new("which").arg("hyprctl").output();
  if !which_hyprctl.is_ok() || !which_hyprctl.as_ref().unwrap().status.success() {
    return Err("hyprctl is not installed. Hyprland must be running.".to_string());
  }

  let output = Command::new("hyprctl")
    .args(&["clients", "-j"])
    .output()
    .map_err(|e| format!("Failed to execute hyprctl: {}", e))?;

  if !output.status.success() {
    return Err(format!(
      "hyprctl command failed: {}",
      String::from_utf8_lossy(&output.stderr)
    ));
  }

  let output_str = String::from_utf8(output.stdout)
    .map_err(|e| format!("Failed to parse hyprctl output: {}", e))?;

  let clients: Vec<serde_json::Value> =
    serde_json::from_str(&output_str).map_err(|e| format!("Failed to parse JSON: {}", e))?;

  let mut windows = vec![WindowInfo {
    id: 0,
    pid: None,
    title: "Entire Screen".to_string(),
    app_name: "System".to_string(),
  }];

  for client in clients {
    let id = client["address"].as_str().unwrap_or("").to_string();
    let pid = client["pid"].as_u64().map(|p| p as u32);
    let title = client["title"].as_str().unwrap_or("").to_string();
    let app_name = client["class"]
      .as_str()
      .unwrap_or("Application")
      .to_string();

    if !title.is_empty() {
      let numeric_id = id.chars().fold(0u32, |acc, c| acc.wrapping_add(c as u32));
      windows.push(WindowInfo {
        id: numeric_id,
        pid,
        title,
        app_name: app_name,
      });
    }
  }

  deduplicate_windows(windows)
}

pub async fn list_windows_sway() -> Result<Vec<WindowInfo>, String> {
  let which_swaymsg = Command::new("which").arg("swaymsg").output();
  if !which_swaymsg.is_ok() || !which_swaymsg.as_ref().unwrap().status.success() {
    return Err("swaymsg is not installed. Sway must be running.".to_string());
  }

  let output = Command::new("swaymsg")
    .args(&["-t", "get_tree"])
    .output()
    .map_err(|e| format!("Failed to execute swaymsg: {}", e))?;

  if !output.status.success() {
    return Err(format!(
      "swaymsg command failed: {}",
      String::from_utf8_lossy(&output.stderr)
    ));
  }

  let output_str = String::from_utf8(output.stdout)
    .map_err(|e| format!("Failed to parse swaymsg output: {}", e))?;

  let tree: serde_json::Value =
    serde_json::from_str(&output_str).map_err(|e| format!("Failed to parse JSON: {}", e))?;

  let mut windows = vec![WindowInfo {
    id: 0,
    pid: None,
    title: "Entire Screen".to_string(),
    app_name: "System".to_string(),
  }];

  extract_sway_windows(&tree, &mut windows);

  deduplicate_windows(windows)
}

fn extract_sway_windows(node: &serde_json::Value, windows: &mut Vec<WindowInfo>) {
  if let Some(nodes) = node["nodes"].as_array() {
    for child in nodes {
      extract_sway_windows(child, windows);
    }
  }

  if node["type"].as_str() == Some("con") && node["app_id"].is_string() {
    let id = node["id"].as_u64().unwrap_or(0) as u32;
    let pid = node["pid"].as_u64().map(|p| p as u32);
    let title = node["name"].as_str().unwrap_or("").to_string();
    let app_name = node["app_id"].as_str().unwrap_or("Application").to_string();

    if !title.is_empty() {
      windows.push(WindowInfo {
        id,
        pid,
        title,
        app_name: app_name,
      });
    }
  }
}
