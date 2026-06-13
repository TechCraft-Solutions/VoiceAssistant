use std::env;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum DisplayServer {
  X11,
  Wayland,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum DesktopEnvironment {
  Gnome,
  Kde,
  Hyprland,
  Sway,
  Other,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum Platform {
  Windows,
  MacOS,
  Linux,
}

pub fn detect_display_server() -> DisplayServer {
  if env::var("WAYLAND_DISPLAY").is_ok()
    || env::var("XDG_SESSION_TYPE").unwrap_or_default() == "wayland"
  {
    DisplayServer::Wayland
  } else {
    DisplayServer::X11
  }
}

pub fn detect_desktop_environment() -> DesktopEnvironment {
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

pub fn detect_platform() -> Platform {
  if cfg!(target_os = "windows") {
    Platform::Windows
  } else if cfg!(target_os = "macos") {
    Platform::MacOS
  } else {
    Platform::Linux
  }
}
