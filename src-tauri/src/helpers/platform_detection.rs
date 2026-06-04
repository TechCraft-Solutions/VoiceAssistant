#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DisplayServer {
  X11,
  Wayland,
  Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DesktopEnvironment {
  Gnome,
  KDE,
  XFCE,
  Sway,
  Hyprland,
  Unknown,
}

pub fn detect_display_server() -> DisplayServer {
  if std::env::var("WAYLAND_DISPLAY").is_ok() {
    return DisplayServer::Wayland;
  }
  if let Ok(session_type) = std::env::var("XDG_SESSION_TYPE") {
    if session_type.to_lowercase() == "wayland" {
      return DisplayServer::Wayland;
    }
    if session_type.to_lowercase() == "x11" {
      return DisplayServer::X11;
    }
  }
  DisplayServer::Unknown
}

pub fn detect_desktop_environment() -> DesktopEnvironment {
  if let Ok(desktop) = std::env::var("XDG_CURRENT_DESKTOP") {
    let desktop = desktop.to_lowercase();
    if desktop.contains("gnome") {
      return DesktopEnvironment::Gnome;
    }
    if desktop.contains("kde") || desktop.contains("plasma") {
      return DesktopEnvironment::KDE;
    }
    if desktop.contains("xfce") {
      return DesktopEnvironment::XFCE;
    }
    if desktop.contains("sway") {
      return DesktopEnvironment::Sway;
    }
    if desktop.contains("hyprland") {
      return DesktopEnvironment::Hyprland;
    }
  }
  DesktopEnvironment::Unknown
}

pub fn detect_platform() -> (DisplayServer, DesktopEnvironment) {
  (detect_display_server(), detect_desktop_environment())
}
