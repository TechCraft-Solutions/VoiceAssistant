use std::process::Command;

pub async fn isGuiApplicationWindow(windowId: u32) -> bool {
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
      let excludedTypes = [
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
      for &excludedType in &excludedTypes {
        if outputStr.contains(excludedType) {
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
