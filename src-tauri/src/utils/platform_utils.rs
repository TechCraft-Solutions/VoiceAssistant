use std::io::Error;
use std::process::Command as OsCommand;

use crate::utils::debug_logger::Logger;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Platform {
  Windows,
  Linux,
  MacOS,
  Android,
  IOS,
}

impl Platform {
  pub fn current() -> Self {
    match std::env::consts::OS {
      "windows" => Platform::Windows,
      "linux" => Platform::Linux,
      "macos" => Platform::MacOS,
      "android" => Platform::Android,
      "ios" => Platform::IOS,
      _ => Platform::Linux,
    }
  }

  pub fn is_mobile(&self) -> bool {
    matches!(self, Platform::Android | Platform::IOS)
  }
}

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

pub fn open_url(url: &str) -> Result<std::process::Child, Error> {
  match Platform::current() {
    Platform::Windows => OsCommand::new("cmd").args(["/C", "start", "", url]).spawn(),
    Platform::Linux => OsCommand::new("xdg-open").arg(url).spawn(),
    Platform::MacOS => OsCommand::new("open").arg(url).spawn(),
    Platform::Android => OsCommand::new("sh")
      .arg("-c")
      .arg(&format!("xdg-open {}", url))
      .spawn(),
    Platform::IOS => OsCommand::new("open").arg(url).spawn(),
  }
}

pub fn kill_process(name: &str) -> Result<std::process::Child, Error> {
  match Platform::current() {
    Platform::Windows => OsCommand::new("taskkill").args(["/IM", name, "/F"]).spawn(),
    Platform::Linux | Platform::MacOS => OsCommand::new("pkill").args(["-f", name]).spawn(),
    Platform::Android => OsCommand::new("am").args(["force-stop", name]).spawn(),
    Platform::IOS => Err(std::io::Error::new(
      std::io::ErrorKind::Unsupported,
      "Not implemented",
    )),
  }
}

pub fn spawn_shell(command: &str) -> Result<std::process::Child, Error> {
  match Platform::current() {
    Platform::Windows => OsCommand::new("cmd").arg("/C").arg(command).spawn(),
    Platform::Linux | Platform::MacOS | Platform::Android | Platform::IOS => {
      OsCommand::new("sh").arg("-c").arg(command).spawn()
    }
  }
}

pub fn play_audio_file(path: &str) -> Result<std::process::Child, Error> {
  match Platform::current() {
    Platform::Windows => OsCommand::new("powershell")
      .args([
        "-c",
        &format!(
          "(New-Object Media.SoundPlayer '{}').PlaySync()",
          path.replace("'", "''")
        ),
      ])
      .spawn(),
    Platform::MacOS => OsCommand::new("afplay").arg(path).spawn(),
    Platform::Linux => OsCommand::new("paplay").arg(path).spawn(),
    Platform::Android | Platform::IOS => Err(std::io::Error::new(
      std::io::ErrorKind::Unsupported,
      "Not implemented",
    )),
  }
}

pub fn kill_audio_processes() {
  if Platform::current() == Platform::Linux {
    let _ = OsCommand::new("pkill").arg("-f").arg("paplay").spawn();
  }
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
