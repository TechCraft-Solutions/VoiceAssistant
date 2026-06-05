use std::collections::HashMap;
use std::process::Command;

pub use detection::{
  detectDesktopEnvironment, detectDisplayServer, detectPlatform, DesktopEnvironment, DisplayServer,
  Platform,
};

pub mod detection;
pub mod fallback;
pub mod filter;
pub mod wayland;
pub mod x11;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WindowInfo {
  pub id: u32,
  pub pid: Option<u32>,
  pub title: String,
  pub app_name: String,
}

fn window_score(title: &str) -> i32 {
  if title.len() > 3 && !title.to_lowercase().starts_with("window ") {
    title.len() as i32 + 10
  } else {
    title.len() as i32
  }
}

pub fn select_best_window<T: AsRef<str>>(windows: Vec<(u32, T)>) -> Option<u32> {
  if windows.is_empty() {
    return None;
  }

  windows
    .into_iter()
    .map(|(id, title)| {
      let title = title.as_ref();
      (id, window_score(title))
    })
    .max_by_key(|&(_, score)| score)
    .map(|(id, _)| id)
}

pub fn select_best_window_info(windows: Vec<WindowInfo>) -> Option<WindowInfo> {
  if windows.is_empty() {
    return None;
  }

  windows
    .into_iter()
    .map(|window| {
      let score = window_score(&window.title);
      (window, score)
    })
    .max_by_key(|&(_, score)| score)
    .map(|(window, _)| window)
}

pub fn screen_capture_option() -> WindowInfo {
  WindowInfo {
    id: 0,
    pid: None,
    title: "Entire Screen".to_string(),
    app_name: "System".to_string(),
  }
}

pub fn deduplicate_windows(windows: Vec<WindowInfo>) -> Result<Vec<WindowInfo>, String> {
  let mut app_windows: HashMap<String, Vec<WindowInfo>> = HashMap::new();

  for window in windows {
    app_windows
      .entry(window.app_name.clone())
      .or_insert(Vec::new())
      .push(window);
  }

  let mut result = Vec::new();
  for (_app, app_wins) in app_windows {
    if let Some(best) = select_best_window_info(app_wins) {
      result.push(best);
    }
  }

  Ok(result)
}

pub struct WindowHelper {}

impl WindowHelper {
  pub async fn list_windows() -> Result<Vec<WindowInfo>, String> {
    let windows = if cfg!(target_os = "windows") {
      Self::list_windows_windows().await
    } else if cfg!(target_os = "macos") {
      Self::list_windows_macos().await
    } else {
      Self::list_windows_linux().await
    };

    windows
  }

  async fn list_windows_windows() -> Result<Vec<WindowInfo>, String> {
    Ok(vec![screen_capture_option()])
  }

  async fn list_windows_macos() -> Result<Vec<WindowInfo>, String> {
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

    let mut windows = vec![screen_capture_option()];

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
              pid: None,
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

  async fn list_windows_linux() -> Result<Vec<WindowInfo>, String> {
    let display_server = detectDisplayServer();
    let desktop_env = detectDesktopEnvironment();

    match (display_server, desktop_env) {
      (DisplayServer::X11, DesktopEnvironment::Gnome) => x11::list_windows_x11_with_wmctrl().await,
      (DisplayServer::X11, DesktopEnvironment::Kde) => x11::list_windows_x11_with_wmctrl().await,
      (DisplayServer::Wayland, DesktopEnvironment::Gnome) => {
        fallback::list_windows_fallback().await
      }
      (DisplayServer::Wayland, DesktopEnvironment::Kde) => fallback::list_windows_fallback().await,
      (DisplayServer::Wayland, DesktopEnvironment::Hyprland) => {
        wayland::list_windows_hyprland().await
      }
      (DisplayServer::Wayland, DesktopEnvironment::Sway) => wayland::list_windows_sway().await,
      _ => fallback::list_windows_fallback().await,
    }
  }
}
