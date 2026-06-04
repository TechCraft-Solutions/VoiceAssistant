use std::collections::HashMap;
use std::process::Command;

use crate::helpers::window::filter::isGuiApplicationWindow;
use crate::helpers::window::x11::{getAppClassLinux, getWindowTitle};
use crate::helpers::window::{selectBestWindow, WindowInfo};

pub async fn listWindowsFallback() -> Result<Vec<WindowInfo>, String> {
  let whichXdotool = Command::new("which").arg("xdotool").output();
  if !whichXdotool.is_ok() || !whichXdotool.as_ref().unwrap().status.success() {
    return Err(
      "xdotool is not installed. Please install it with: sudo apt install xdotool".to_string(),
    );
  }

  let mut windowIds: Vec<u32> = Vec::new();

  let output = Command::new("xdotool")
    .args(&["search", "--onlyvisible", "--name", ".*"])
    .output();

  if let Ok(output) = output {
    if output.status.success() {
      let outputStr = String::from_utf8(output.stdout)
        .map_err(|e| format!("Failed to parse xdotool output: {}", e))?;

      windowIds = outputStr
        .trim()
        .lines()
        .filter_map(|line| line.trim().parse::<u32>().ok())
        .filter(|&id| id != 0)
        .collect();
    }
  }

  if windowIds.is_empty() {
    let output = Command::new("xdotool")
      .args(&["search", "--onlyvisible", "--class", ".*"])
      .output();

    if let Ok(output) = output {
      if output.status.success() {
        let outputStr = String::from_utf8(output.stdout)
          .map_err(|e| format!("Failed to parse xdotool class output: {}", e))?;

        windowIds = outputStr
          .trim()
          .lines()
          .filter_map(|line| line.trim().parse::<u32>().ok())
          .filter(|&id| id != 0)
          .filter(|&id| !windowIds.contains(&id))
          .collect();
      }
    }
  }

  if windowIds.is_empty() {
    let output = Command::new("xdotool")
      .args(&["search", "--onlyvisible", "--all"])
      .output();

    if let Ok(output) = output {
      if output.status.success() {
        let outputStr = String::from_utf8(output.stdout)
          .map_err(|e| format!("Failed to parse xdotool all output: {}", e))?;

        windowIds = outputStr
          .trim()
          .lines()
          .filter_map(|line| line.trim().parse::<u32>().ok())
          .filter(|&id| id != 0)
          .filter(|&id| !windowIds.contains(&id))
          .collect();
      }
    }
  }

  let mut windows = vec![WindowInfo {
    id: 0,
    pid: None,
    title: "Entire Screen".to_string(),
    appName: "System".to_string(),
  }];

  let mut validWindows = Vec::new();
  for &id in &windowIds {
    if isGuiApplicationWindow(id).await {
      validWindows.push(id);
    }
  }

  let mut appWindows: HashMap<String, Vec<(u32, String)>> = HashMap::new();

  for id in validWindows {
    let title = getWindowTitle(id).await.unwrap_or_else(|_| "".to_string());
    let appName = getAppClassLinux(id)
      .await
      .unwrap_or_else(|_| "Application".to_string());

    appWindows
      .entry(appName)
      .or_insert(Vec::new())
      .push((id, title));
  }

  let mut finalWindowIds = Vec::new();
  for (_app, windows) in appWindows {
    if let Some(best_id) = selectBestWindow(windows) {
      finalWindowIds.push(best_id);
    }
  }

  for id in finalWindowIds {
    let title = getWindowTitle(id)
      .await
      .unwrap_or_else(|_| format!("Window {}", id));
    let appName = getAppClassLinux(id)
      .await
      .unwrap_or_else(|_| "Application".to_string());
    let pid = crate::helpers::window::x11::getWindowPid(id).await;

    windows.push(WindowInfo {
      id,
      pid,
      title,
      appName: appName,
    });
  }

  Ok(windows)
}
