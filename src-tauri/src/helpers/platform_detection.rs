use crate::helpers::debug_logger::Logger;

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

pub fn detect_display_server(logger: &Logger) -> DisplayServer {
  logger.debug("PlatformDetection: Detecting display server");

  if std::env::var("WAYLAND_DISPLAY").is_ok() {
    logger.debug("PlatformDetection: Detected Wayland via WAYLAND_DISPLAY");
    return DisplayServer::Wayland;
  }
  if let Ok(session_type) = std::env::var("XDG_SESSION_TYPE") {
    if session_type.to_lowercase() == "wayland" {
      logger.debug("PlatformDetection: Detected Wayland via XDG_SESSION_TYPE");
      return DisplayServer::Wayland;
    }
    if session_type.to_lowercase() == "x11" {
      logger.debug("PlatformDetection: Detected X11 via XDG_SESSION_TYPE");
      return DisplayServer::X11;
    }
  }
  logger.debug("PlatformDetection: Display server unknown");
  DisplayServer::Unknown
}

pub fn detect_desktop_environment(logger: &Logger) -> DesktopEnvironment {
  logger.debug("PlatformDetection: Detecting desktop environment");

  if let Ok(desktop) = std::env::var("XDG_CURRENT_DESKTOP") {
    let desktop = desktop.to_lowercase();
    if desktop.contains("gnome") {
      logger.debug("PlatformDetection: Detected GNOME desktop environment");
      return DesktopEnvironment::Gnome;
    }
    if desktop.contains("kde") || desktop.contains("plasma") {
      logger.debug("PlatformDetection: Detected KDE/Plasma desktop environment");
      return DesktopEnvironment::KDE;
    }
    if desktop.contains("xfce") {
      logger.debug("PlatformDetection: Detected XFCE desktop environment");
      return DesktopEnvironment::XFCE;
    }
    if desktop.contains("sway") {
      logger.debug("PlatformDetection: Detected Sway desktop environment");
      return DesktopEnvironment::Sway;
    }
    if desktop.contains("hyprland") {
      logger.debug("PlatformDetection: Detected Hyprland desktop environment");
      return DesktopEnvironment::Hyprland;
    }
  }
  logger.debug("PlatformDetection: Desktop environment unknown");
  DesktopEnvironment::Unknown
}

pub fn detect_platform(logger: &Logger) -> (DisplayServer, DesktopEnvironment) {
  logger.debug("PlatformDetection: Detecting full platform");
  let result = (
    detect_display_server(logger),
    detect_desktop_environment(logger),
  );
  logger.debug(&format!(
    "PlatformDetection: Platform detection complete - {:?}",
    result
  ));
  result
}
