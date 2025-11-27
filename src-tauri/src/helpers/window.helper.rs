/* sys lib */
use std::process::Command;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[allow(non_snake_case)]
pub struct WindowInfo {
  pub id: u32,
  pub title: String,
  pub appName: String,
}

#[allow(non_snake_case)]
pub struct WindowHelper {}

impl WindowHelper {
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
    let whichXdotool = Command::new("which").arg("xdotool").output();
    let whichXprop = Command::new("which").arg("xprop").output();

    if whichXdotool.is_ok() && whichXdotool.as_ref().unwrap().status.success() {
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
        title: "Entire Screen".to_string(),
        appName: "System".to_string(),
      }];

      for id in windowIds {
        let title = {
          let mut foundTitle = String::new();
          let wmNameOutput = Command::new("xprop")
            .args(&["-id", &id.to_string(), "WM_NAME"])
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
                      foundTitle = extractedTitle;
                      break;
                    }
                  }
                }
              }
            }
          }

          if foundTitle.is_empty() {
            let titleOutput = Command::new("xdotool")
              .args(&["getwindowname", &id.to_string()])
              .output();

            if let Ok(titleOutput) = titleOutput {
              if titleOutput.status.success() {
                String::from_utf8(titleOutput.stdout)
                  .unwrap_or_else(|_| format!("Window {}", id))
                  .trim()
                  .to_string()
              } else {
                format!("Window {}", id)
              }
            } else {
              format!("Window {}", id)
            }
          } else {
            foundTitle
          }
        };

        let appName = if whichXprop.is_ok() && whichXprop.as_ref().unwrap().status.success() {
          Self::getAppClassLinux(id).await.unwrap_or_else(|_| {
            if title.to_lowercase().contains("firefox") {
              "Firefox".to_string()
            } else if title.to_lowercase().contains("chrome")
              || title.to_lowercase().contains("chromium")
            {
              "Chrome".to_string()
            } else if title.to_lowercase().contains("code")
              || title.to_lowercase().contains("visual studio")
            {
              "VS Code".to_string()
            } else if title.to_lowercase().contains("terminal") {
              "Terminal".to_string()
            } else if title.to_lowercase().contains("libreoffice") {
              "LibreOffice".to_string()
            } else if title.to_lowercase().contains("thunderbird") {
              "Thunderbird".to_string()
            } else if title.to_lowercase().contains("evolution") {
              "Evolution".to_string()
            } else {
              "Application".to_string()
            }
          })
        } else {
          "Application".to_string()
        };

        windows.push(WindowInfo {
          id,
          title,
          appName: appName,
        });
      }

      Ok(windows)
    } else {
      Ok(vec![WindowInfo {
        id: 0,
        title: "Entire Screen".to_string(),
        appName: "System".to_string(),
      }])
    }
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
