use std::collections::HashMap;
use std::process::Command;

pub use detection::{
  detectDesktopEnvironment, detectDisplayServer, detectPlatform, DesktopEnvironment, DisplayServer,
  Platform,
};

pub mod detection;
pub mod fallback;
pub mod filter;
pub mod selection;
pub mod wayland;
pub mod x11;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[allow(non_snake_case)]
pub struct WindowInfo {
  pub id: u32,
  pub pid: Option<u32>,
  pub title: String,
  pub appName: String,
}

pub fn selectBestWindow<T: AsRef<str>>(windows: Vec<(u32, T)>) -> Option<u32> {
  if windows.is_empty() {
    return None;
  }

  let mut best = None;
  let mut bestScore = 0;

  for (id, title) in windows {
    let title = title.as_ref();
    let score = if title.len() > 3 && !title.to_lowercase().starts_with("window ") {
      title.len() as i32 + 10
    } else {
      title.len() as i32
    };

    if score > bestScore {
      best = Some(id);
      bestScore = score;
    }
  }

  best
}

pub fn selectBestWindowInfo(windows: Vec<WindowInfo>) -> Option<WindowInfo> {
  if windows.is_empty() {
    return None;
  }

  let mut best = None;
  let mut bestScore = 0;

  for window in windows {
    let score = if window.title.len() > 3 && !window.title.to_lowercase().starts_with("window ") {
      window.title.len() as i32 + 10
    } else {
      window.title.len() as i32
    };

    if score > bestScore {
      best = Some(window);
      bestScore = score;
    }
  }

  best
}

pub fn deduplicateWindows(windows: Vec<WindowInfo>) -> Result<Vec<WindowInfo>, String> {
  let mut appWindows: HashMap<String, Vec<WindowInfo>> = HashMap::new();

  for window in windows {
    appWindows
      .entry(window.appName.clone())
      .or_insert(Vec::new())
      .push(window);
  }

  let mut result = Vec::new();
  for (_app, app_wins) in appWindows {
    if let Some(best) = selectBestWindowInfo(app_wins) {
      result.push(best);
    }
  }

  Ok(result)
}

#[allow(non_snake_case)]
pub struct WindowHelper {}

#[allow(non_snake_case)]
impl WindowHelper {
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

  async fn listWindowsWindows() -> Result<Vec<WindowInfo>, String> {
    Ok(vec![WindowInfo {
      id: 0,
      pid: None,
      title: "Entire Screen".to_string(),
      appName: "System".to_string(),
    }])
  }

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

    let outputStr = String::from_utf8(output.stdout)
      .map_err(|e| format!("Failed to parse AppleScript output: {}", e))?;

    let mut windows = vec![WindowInfo {
      id: 0,
      pid: None,
      title: "Entire Screen".to_string(),
      appName: "System".to_string(),
    }];

    let mut idCounter = 1;
    for line in outputStr.trim().split('\n') {
      if !line.trim().is_empty() {
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() >= 2 {
          let appName = parts[0].trim().to_string();
          let windowTitle = parts[1].trim().to_string();

          if !windowTitle.is_empty() {
            windows.push(WindowInfo {
              id: idCounter,
              pid: None,
              title: windowTitle,
              appName,
            });
            idCounter += 1;
          }
        }
      }
    }

    Ok(windows)
  }

  async fn listWindowsLinux() -> Result<Vec<WindowInfo>, String> {
    let display_server = detectDisplayServer();
    let desktop_env = detectDesktopEnvironment();

    match (display_server, desktop_env) {
      (DisplayServer::X11, DesktopEnvironment::Gnome) => x11::listWindowsX11WithWmctrl().await,
      (DisplayServer::X11, DesktopEnvironment::Kde) => x11::listWindowsX11WithWmctrl().await,
      (DisplayServer::Wayland, DesktopEnvironment::Gnome) => fallback::listWindowsFallback().await,
      (DisplayServer::Wayland, DesktopEnvironment::Kde) => fallback::listWindowsFallback().await,
      (DisplayServer::Wayland, DesktopEnvironment::Hyprland) => {
        wayland::listWindowsHyprland().await
      }
      (DisplayServer::Wayland, DesktopEnvironment::Sway) => wayland::listWindowsSway().await,
      _ => fallback::listWindowsFallback().await,
    }
  }
}
