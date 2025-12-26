/* sys lib */
use std::env;
use std::process::Command;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[allow(non_snake_case)]
pub struct WindowInfo {
  pub id: u32,
  pub pid: Option<u32>,
  pub title: String,
  pub appName: String,
}

#[derive(Debug)]
enum DisplayServer {
  X11,
  Wayland,
}

#[derive(Debug)]
enum DesktopEnvironment {
  Gnome,
  Kde,
  Hyprland,
  Sway,
  Other,
}

#[allow(non_snake_case)]
pub struct WindowHelper {}

impl WindowHelper {
  #[allow(non_snake_case)]
  fn detectDisplayServer() -> DisplayServer {
    if env::var("WAYLAND_DISPLAY").is_ok()
      || env::var("XDG_SESSION_TYPE").unwrap_or_default() == "wayland"
    {
      DisplayServer::Wayland
    } else {
      DisplayServer::X11
    }
  }

  #[allow(non_snake_case)]
  fn detectDesktopEnvironment() -> DesktopEnvironment {
    let desktop = env::var("XDG_CURRENT_DESKTOP")
      .unwrap_or_default()
      .to_lowercase();
    if desktop.contains("gnome") {
      DesktopEnvironment::Gnome
    } else if desktop.contains("kde") {
      DesktopEnvironment::Kde
    } else if desktop.contains("hyprland") {
      DesktopEnvironment::Hyprland
    } else if desktop.contains("sway") {
      DesktopEnvironment::Sway
    } else {
      DesktopEnvironment::Other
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
      pid: None,
      title: "Entire Screen".to_string(),
      appName: "System".to_string(),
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

  #[allow(non_snake_case)]
  async fn listWindowsLinux() -> Result<Vec<WindowInfo>, String> {
    let display_server = Self::detectDisplayServer();
    let desktop_env = Self::detectDesktopEnvironment();

    match (display_server, desktop_env) {
      (DisplayServer::X11, DesktopEnvironment::Gnome) => Self::listWindowsGnomeX11().await,
      (DisplayServer::X11, DesktopEnvironment::Kde) => Self::listWindowsKdeX11().await,
      (DisplayServer::Wayland, DesktopEnvironment::Gnome) => Self::listWindowsGnomeWayland().await,
      (DisplayServer::Wayland, DesktopEnvironment::Kde) => Self::listWindowsKdeWayland().await,
      (DisplayServer::Wayland, DesktopEnvironment::Hyprland) => Self::listWindowsHyprland().await,
      (DisplayServer::Wayland, DesktopEnvironment::Sway) => Self::listWindowsSway().await,
      _ => Self::listWindowsFallback().await,
    }
  }

  #[allow(non_snake_case)]
  async fn listWindowsGnomeX11() -> Result<Vec<WindowInfo>, String> {
    Self::listWindowsX11WithWmctrl().await
  }

  #[allow(non_snake_case)]
  async fn listWindowsKdeX11() -> Result<Vec<WindowInfo>, String> {
    Self::listWindowsX11WithWmctrl().await
  }

  #[allow(non_snake_case)]
  async fn listWindowsX11WithWmctrl() -> Result<Vec<WindowInfo>, String> {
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
          let appName = Self::getAppClassLinux(id)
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

    Self::deduplicateWindows(windows)
  }

  #[allow(non_snake_case)]
  async fn listWindowsGnomeWayland() -> Result<Vec<WindowInfo>, String> {
    let whichBusctl = Command::new("which").arg("busctl").output();
    if !whichBusctl.is_ok() || !whichBusctl.as_ref().unwrap().status.success() {
      return Err(
        "busctl is not installed. Please install it with: sudo apt install systemd".to_string(),
      );
    }

    Self::listWindowsFallback().await
  }

  #[allow(non_snake_case)]
  async fn listWindowsKdeWayland() -> Result<Vec<WindowInfo>, String> {
    Self::listWindowsFallback().await
  }

  #[allow(non_snake_case)]
  async fn listWindowsHyprland() -> Result<Vec<WindowInfo>, String> {
    let whichHyprctl = Command::new("which").arg("hyprctl").output();
    if !whichHyprctl.is_ok() || !whichHyprctl.as_ref().unwrap().status.success() {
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

    let outputStr = String::from_utf8(output.stdout)
      .map_err(|e| format!("Failed to parse hyprctl output: {}", e))?;

    let clients: Vec<serde_json::Value> =
      serde_json::from_str(&outputStr).map_err(|e| format!("Failed to parse JSON: {}", e))?;

    let mut windows = vec![WindowInfo {
      id: 0,
      pid: None,
      title: "Entire Screen".to_string(),
      appName: "System".to_string(),
    }];

    for client in clients {
      let id = client["address"].as_str().unwrap_or("").to_string();
      let pid = client["pid"].as_u64().map(|p| p as u32);
      let title = client["title"].as_str().unwrap_or("").to_string();
      let appName = client["class"]
        .as_str()
        .unwrap_or("Application")
        .to_string();

      if !title.is_empty() {
        let numericId = id.chars().fold(0u32, |acc, c| acc.wrapping_add(c as u32));
        windows.push(WindowInfo {
          id: numericId,
          pid,
          title,
          appName: appName,
        });
      }
    }

    Self::deduplicateWindows(windows)
  }

  #[allow(non_snake_case)]
  async fn listWindowsSway() -> Result<Vec<WindowInfo>, String> {
    let whichSwaymsg = Command::new("which").arg("swaymsg").output();
    if !whichSwaymsg.is_ok() || !whichSwaymsg.as_ref().unwrap().status.success() {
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

    let outputStr = String::from_utf8(output.stdout)
      .map_err(|e| format!("Failed to parse swaymsg output: {}", e))?;

    let tree: serde_json::Value =
      serde_json::from_str(&outputStr).map_err(|e| format!("Failed to parse JSON: {}", e))?;

    let mut windows = vec![WindowInfo {
      id: 0,
      pid: None,
      title: "Entire Screen".to_string(),
      appName: "System".to_string(),
    }];

    Self::extractSwayWindows(&tree, &mut windows);

    Self::deduplicateWindows(windows)
  }

  #[allow(non_snake_case)]
  fn extractSwayWindows(node: &serde_json::Value, windows: &mut Vec<WindowInfo>) {
    if let Some(nodes) = node["nodes"].as_array() {
      for child in nodes {
        Self::extractSwayWindows(child, windows);
      }
    }

    if node["type"].as_str() == Some("con") && node["app_id"].is_string() {
      let id = node["id"].as_u64().unwrap_or(0) as u32;
      let pid = node["pid"].as_u64().map(|p| p as u32);
      let title = node["name"].as_str().unwrap_or("").to_string();
      let appName = node["app_id"].as_str().unwrap_or("Application").to_string();

      if !title.is_empty() {
        windows.push(WindowInfo {
          id,
          pid,
          title,
          appName: appName,
        });
      }
    }
  }

  #[allow(non_snake_case)]
  async fn listWindowsFallback() -> Result<Vec<WindowInfo>, String> {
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
      if Self::isGuiApplicationWindow(id).await {
        validWindows.push(id);
      }
    }

    use std::collections::HashMap;
    let mut appWindows: HashMap<String, Vec<(u32, String)>> = HashMap::new();

    for id in validWindows {
      let title = Self::get_window_title(id)
        .await
        .unwrap_or_else(|_| "".to_string());
      let appName = Self::getAppClassLinux(id)
        .await
        .unwrap_or_else(|_| "Application".to_string());

      appWindows
        .entry(appName)
        .or_insert(Vec::new())
        .push((id, title));
    }

    let mut finalWindowIds = Vec::new();
    for (_app, windows) in appWindows {
      if let Some(best_id) = Self::select_best_window(windows) {
        finalWindowIds.push(best_id);
      }
    }

    for id in finalWindowIds {
      let title = Self::get_window_title(id)
        .await
        .unwrap_or_else(|_| format!("Window {}", id));
      let appName = Self::getAppClassLinux(id)
        .await
        .unwrap_or_else(|_| "Application".to_string());
      let pid = Self::getWindowPid(id).await;

      windows.push(WindowInfo {
        id,
        pid,
        title,
        appName: appName,
      });
    }

    Ok(windows)
  }

  #[allow(non_snake_case)]
  async fn get_window_title(windowId: u32) -> Result<String, String> {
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

  #[allow(non_snake_case)]
  fn deduplicateWindows(mut windows: Vec<WindowInfo>) -> Result<Vec<WindowInfo>, String> {
    use std::collections::HashMap;
    let mut appWindows: HashMap<String, Vec<WindowInfo>> = HashMap::new();

    for window in windows {
      appWindows
        .entry(window.appName.clone())
        .or_insert(Vec::new())
        .push(window);
    }

    let mut result = Vec::new();
    for (_app, mut app_wins) in appWindows {
      if let Some(best) = Self::selectBestWindowInfo(app_wins) {
        result.push(best);
      }
    }

    Ok(result)
  }

  #[allow(non_snake_case)]
  fn selectBestWindowInfo(windows: Vec<WindowInfo>) -> Option<WindowInfo> {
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

  #[allow(non_snake_case)]
  async fn getWindowPid(window_id: u32) -> Option<u32> {
    let output = Command::new("xprop")
      .args(&["-id", &window_id.to_string(), "_NET_WM_PID"])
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

  #[allow(non_snake_case)]
  fn select_best_window(windows: Vec<(u32, String)>) -> Option<u32> {
    if windows.is_empty() {
      return None;
    }

    let mut best = None;
    let mut bestScore = 0;

    for (id, title) in windows {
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

  #[allow(non_snake_case)]
  async fn isGuiApplicationWindow(windowId: u32) -> bool {
    if let Ok(output) = Command::new("xprop")
      .args(&["-id", &windowId.to_string(), "WM_STATE"])
      .output()
    {
      if output.status.success() {
        let outputStr = String::from_utf8_lossy(&output.stdout);
        if !outputStr.contains("WM_STATE") || outputStr.contains("WithdrawnState") {
          return false;
        }
      } else {
        return false;
      }
    } else {
      return false;
    }

    if let Ok(output) = Command::new("xprop")
      .args(&["-id", &windowId.to_string(), "WM_TRANSIENT_FOR"])
      .output()
    {
      if output.status.success() {
        let outputStr = String::from_utf8_lossy(&output.stdout);
        if outputStr.contains("WM_TRANSIENT_FOR") && outputStr.contains("window id #") {
          return false;
        }
      }
    }

    if let Ok(output) = Command::new("xprop")
      .args(&["-id", &windowId.to_string(), "_NET_WM_WINDOW_TYPE"])
      .output()
    {
      if output.status.success() {
        let outputStr = String::from_utf8_lossy(&output.stdout);
        let excluded_types = [
          "_NET_WM_WINDOW_TYPE_DESKTOP",
          "_NET_WM_WINDOW_TYPE_DOCK",
          "_NET_WM_WINDOW_TYPE_TOOLBAR",
          "_NET_WM_WINDOW_TYPE_MENU",
          "_NET_WM_WINDOW_TYPE_UTILITY",
          "_NET_WM_WINDOW_TYPE_SPLASH",
          "_NET_WM_WINDOW_TYPE_DIALOG",
          "_NET_WM_WINDOW_TYPE_DROPDOWN_MENU",
          "_NET_WM_WINDOW_TYPE_POPUP_MENU",
          "_NET_WM_WINDOW_TYPE_TOOLTIP",
          "_NET_WM_WINDOW_TYPE_NOTIFICATION",
          "_NET_WM_WINDOW_TYPE_COMBO",
          "_NET_WM_WINDOW_TYPE_DND",
        ];
        for &excluded_type in &excluded_types {
          if outputStr.contains(excluded_type) {
            return false;
          }
        }
      }
    }

    if let Ok(output) = Command::new("xprop")
      .args(&["-id", &windowId.to_string(), "WM_NAME"])
      .output()
    {
      if output.status.success() {
        let outputStr = String::from_utf8_lossy(&output.stdout);
        if !outputStr.contains("WM_NAME") {
          return false;
        }

        for line in outputStr.lines() {
          if line.contains("WM_NAME") && line.contains('"') {
            let parts: Vec<&str> = line.split('"').collect();
            if parts.len() >= 2 {
              let title = parts[1].trim();
              if title.is_empty() || title == "xwininfo" {
                return false;
              }
            }
          }
        }
      } else {
        return false;
      }
    } else {
      return false;
    }

    true
  }

  #[allow(non_snake_case)]
  async fn getAppClassLinux(windowId: u32) -> Result<String, String> {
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

    let outputStr = String::from_utf8(output.stdout)
      .map_err(|e| format!("Failed to parse xprop output: {}", e))?;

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
}
