use std::process::Command as OsCommand;
use std::sync::{Arc, Mutex};

use crate::errors::MutexResult;
use crate::helpers::debug_logger::Logger;
use crate::helpers::platform_utils::Platform;
use crate::models::voice_config::Language;

pub use super::commands::{extract_song_info, parse_music_query, MusicSearchQuery};
pub use super::playback::{MusicApp, MusicPlayerInfo};

pub struct MusicService {
  detected_apps: Arc<Mutex<Vec<MusicPlayerInfo>>>,
  logger: Logger,
}

impl MusicService {
  pub fn new(logger: Logger) -> Self {
    Self {
      detected_apps: Arc::new(Mutex::new(Vec::new())),
      logger,
    }
  }

  pub fn initialize(&self) {
    self.logger.debug("Music Service: Starting initialization");
    self.detect_music_apps();
    let apps = match self.detected_apps.lock_result() {
      Ok(guard) => guard,
      Err(e) => {
        self
          .logger
          .error(&format!("Music Service: Failed to lock apps: {}", e));
        return;
      }
    };
    let installed_count = apps.iter().filter(|a| a.installed).count();
    self.logger.success(&format!(
      "Music Service: Initialized, found {} installed music apps",
      installed_count
    ));
  }

  pub fn detect_music_apps(&self) {
    let mut apps = Vec::new();

    for app in [
      MusicApp::Spotify,
      MusicApp::YouTubeMusic,
      MusicApp::AppleMusic,
      MusicApp::Deezer,
      MusicApp::Tidal,
      MusicApp::AmazonMusic,
      MusicApp::WebBrowser,
    ] {
      let info = self.check_app_installed(&app);
      apps.push(info);
    }

    let mut detected = match self.detected_apps.lock_result() {
      Ok(guard) => guard,
      Err(e) => {
        self.logger.error(&format!(
          "Music Service: Failed to lock detected apps: {}",
          e
        ));
        return;
      }
    };
    *detected = apps;
  }

  fn check_app_installed(&self, app: &MusicApp) -> MusicPlayerInfo {
    let executables = app.get_executable_names();
    let platform = Platform::current();

    let path = match platform {
      Platform::Windows => self.find_windows_executable(&executables),
      Platform::Linux => self.find_linux_executable(&executables),
      Platform::MacOS => self.find_macos_executable(&executables),
      _ => None,
    };

    MusicPlayerInfo {
      app: app.clone(),
      installed: path.is_some(),
      path,
    }
  }

  fn find_windows_executable(&self, names: &[String]) -> Option<String> {
    for name in names {
      let output = OsCommand::new("where").arg(name).output().ok()?;

      if output.status.success() {
        let path = String::from_utf8_lossy(&output.stdout);
        return Some(path.lines().next()?.trim().to_string());
      }
    }
    None
  }

  fn find_linux_executable(&self, names: &[String]) -> Option<String> {
    for name in names {
      let output = OsCommand::new("which").arg(name).output().ok()?;
      if output.status.success() {
        let path = String::from_utf8_lossy(&output.stdout);
        return Some(path.trim().to_string());
      }

      if name.contains('.') {
        let output = OsCommand::new("flatpak")
          .arg("list")
          .arg("--columns=application")
          .output()
          .ok()?;
        if output.status.success() {
          let stdout = String::from_utf8_lossy(&output.stdout);
          if stdout.lines().any(|l| l.trim() == name) {
            return Some(format!("flatpak run {}", name));
          }
        }
      }

      let output = OsCommand::new("snap").arg("list").output().ok();
      if let Some(out) = output {
        if out.status.success() {
          let stdout = String::from_utf8_lossy(&out.stdout);
          if stdout
            .lines()
            .any(|l| l.split_whitespace().next() == Some(name))
          {
            return Some(format!("snap run {}", name));
          }
        }
      }

      let output = OsCommand::new("pgrep").arg("-f").arg(name).output().ok()?;

      if output.status.success() {
        let pid_str = String::from_utf8_lossy(&output.stdout);
        if let Some(pid) = pid_str.lines().next() {
          let exe_output = OsCommand::new("readlink")
            .arg("-f")
            .arg(format!("/proc/{}/exe", pid.trim()))
            .output()
            .ok()?;

          if exe_output.status.success() {
            return Some(
              String::from_utf8_lossy(&exe_output.stdout)
                .trim()
                .to_string(),
            );
          }
        }
      }
    }
    None
  }

  fn find_macos_executable(&self, names: &[String]) -> Option<String> {
    for name in names {
      let output = OsCommand::new("which").arg(name).output().ok()?;

      if output.status.success() {
        let path = String::from_utf8_lossy(&output.stdout);
        return Some(path.trim().to_string());
      }

      if name.contains(".app") {
        let search_paths = [
          format!("/Applications/{}", name),
          format!("~/Applications/{}", name),
        ];

        for path in &search_paths {
          let expanded_path = if path.starts_with("~/") {
            let home = std::env::var("HOME").unwrap_or_default();
            path.replacen("~/", &format!("{}/", home), 1)
          } else {
            path.clone()
          };

          if std::path::Path::new(&expanded_path).exists() {
            return Some(expanded_path);
          }
        }
      }
    }
    None
  }

  pub fn parse_music_query(
    &self,
    voice_input: &str,
    language: &Language,
  ) -> Option<MusicSearchQuery> {
    parse_music_query(voice_input, language)
  }

  pub fn get_available_apps(&self) -> Vec<MusicPlayerInfo> {
    match self.detected_apps.lock_result() {
      Ok(guard) => guard.clone(),
      Err(_) => Vec::new(),
    }
  }

  pub fn get_preferred_app(&self) -> Option<MusicPlayerInfo> {
    let apps = match self.detected_apps.lock_result() {
      Ok(guard) => guard,
      Err(_) => return None,
    };

    let priority = [
      MusicApp::Spotify,
      MusicApp::YouTubeMusic,
      MusicApp::AppleMusic,
      MusicApp::Deezer,
      MusicApp::Tidal,
      MusicApp::AmazonMusic,
      MusicApp::WebBrowser,
    ];

    for app_type in &priority {
      if let Some(app) = apps
        .iter()
        .find(|a| std::mem::discriminant(&a.app) == std::mem::discriminant(app_type) && a.installed)
      {
        return Some(app.clone());
      }
    }

    None
  }

  pub fn play_music(
    &self,
    query: &MusicSearchQuery,
    app_info: &MusicPlayerInfo,
  ) -> Result<(), String> {
    let search_url = app_info.app.get_search_url(&query.query);

    self.logger.debug(&format!(
      "Music Service: Playing '{}' using {} (Path: {:?})",
      query.query,
      app_info.app.get_name(),
      app_info.path
    ));

    let result = match Platform::current() {
      Platform::Windows => {
        if search_url.starts_with("spotify:") {
          OsCommand::new("cmd")
            .args(["/C", "start", "", &search_url])
            .spawn()
        } else if let Some(path) = &app_info.path {
          if matches!(app_info.app, MusicApp::WebBrowser) {
            OsCommand::new("cmd")
              .args(["/C", "start", &search_url])
              .spawn()
          } else {
            OsCommand::new(path).arg(&search_url).spawn()
          }
        } else {
          OsCommand::new("cmd")
            .args(["/C", "start", &search_url])
            .spawn()
        }
      }
      Platform::Linux => {
        if search_url.starts_with("spotify:") {
          if let Some(path) = &app_info.path {
            OsCommand::new(path).arg(&search_url).spawn()
          } else {
            OsCommand::new("spotify").arg(&search_url).spawn()
          }
        } else if let Some(path) = &app_info.path {
          if matches!(app_info.app, MusicApp::WebBrowser) {
            OsCommand::new("xdg-open").arg(&search_url).spawn()
          } else if let Some(app_id) = path.strip_prefix("flatpak run ") {
            OsCommand::new("flatpak")
              .args(["run", app_id, &search_url])
              .spawn()
          } else if let Some(snap_name) = path.strip_prefix("snap run ") {
            OsCommand::new("snap")
              .args(["run", snap_name, &search_url])
              .spawn()
          } else {
            OsCommand::new("sh")
              .args(["-c", &format!("\"{}\" \"{}\"", path, search_url)])
              .spawn()
          }
        } else {
          OsCommand::new("xdg-open").arg(&search_url).spawn()
        }
      }
      Platform::MacOS => {
        if let Some(path) = &app_info.path {
          if path.ends_with(".app") {
            OsCommand::new("open")
              .arg("-a")
              .arg(path)
              .arg(&search_url)
              .spawn()
          } else {
            OsCommand::new(path).arg(&search_url).spawn()
          }
        } else {
          OsCommand::new("open").arg(&search_url).spawn()
        }
      }
      _ => return Err(format!("Unsupported platform: {:?}", Platform::current())),
    };

    match result {
      Ok(_) => {
        self.logger.success(&format!(
          "Music Service: Successfully opened music search for '{}' in {}",
          query.query,
          app_info.app.get_name()
        ));
        Ok(())
      }
      Err(e) => {
        self
          .logger
          .error(&format!("Music Service: Failed to open music: {}", e));
        Err(format!("Failed to open music player: {}", e))
      }
    }
  }
}
